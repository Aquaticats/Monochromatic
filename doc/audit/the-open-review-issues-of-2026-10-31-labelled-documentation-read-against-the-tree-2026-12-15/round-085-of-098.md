# Round 085 of 098: documentation issues with verdicts and loss classes

This file records the verdict,
evidence,
real-run state and loss class for 20 open `documentation` issues of the 2026-10-31 repository review,
read against `origin/main` at `0f342f56396feb6544e6c7a6a8bc93e51a0b0619`.
It is unapproved and non-final;
a Pi run on the project's writer wrote it and nobody has checked it.
No repository file was changed and nothing was posted to GitHub.

## Counts

- Verdict `holds` on 20 issues.
- Verdict `no longer holds` on 0 issues.
- Verdict `cannot tell` on 0 issues.

## Entries

### Issue 5680

Verdict:
`holds`.
Evidence:
`package/hyperscript/core/README.md:28` reads "`<table>`",
and `package/hyperscript/core/README.md:63` reads "`</table>`",
an HTML table still used for the shared exports section.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The markup breaks rule `MD5` and leaves the export list readable,
with nobody misled.

### Issue 5681

Verdict:
`holds`.
Evidence:
`doc/planning/task-slice-pants-migration.md:104` reads "The naming convention at `mise.toml:624-625`",
while `mise.toml:624` reads "`{{vars.dispatch_workspace_node}}`",
and `mise.toml:625` reads "`runWorkspaceNode('package/monorepo-task/core-exec', 'tsc-filter', ['--build'])`";
the naming comment now stands at `mise.toml:648`,
and the record carries no in-place note.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the cite lands on unrelated config and must search for the comment.

### Issue 5682

Verdict:
`holds`.
Evidence:
`doc/planning/teaching-skill-research-feedback.md:282` reads "`[eef-feedback]: https://educationendowmentfoundation.org.uk/education-evidence/teaching-learning-toolkit/feedback`",
and lines 282 to 287 still cite all six external sources as bare URLs,
without a `#:~:text=` fragment or selection permalink.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking a claim must search each cited page for the passage it rests on.

### Issue 5683

Verdict:
`holds`.
Evidence:
`doc/planning/test-harness-execution-architecture.md:113` cites "`mise.toml:592` and `:593`",
and line 118 cites "`mise.toml:341`";
today `mise.toml:592` reads "`await runTestFiles(files, [])`",
`:593` reads "`{{vars.forwarded_arguments_marker}}`",
the cited spawn and await stand at `mise.toml:418` and `:420`,
and the timeout comment stands at `mise.toml:37`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking the cited lines lands on unrelated content and must search for them.

### Issue 5684

Verdict:
`holds`.
Evidence:
`doc/planning/the-lane-contest.md:33` reads "The repair lane INHERITS.",
line 60 reads "THE ORIGINAL IS THE STANDARD,",
line 79 reads "NO SINGLE MODEL DECIDES,",
and line 218 reads "THE PROVIDER'S OWN ALIASES STAY REFUSED,",
with many further ALL-CAPS emphasis instances in the file.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The caps break rule `WR3` and leave the meaning intact,
with nobody misled.

### Issue 5686

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-artifact-terminals-and-renamed-keys.md:126` cites "`consolidate-settle.ts:379`",
where `package/translation-repair/consolidate/src/consolidate-settle.ts:379` now reads "forfeits that standing past an undecided gate";
line 145 cites "`translate-judge.ts:439`",
which now reads "`shipPastDecline,`";
line 158 cites "`translate-judge.ts:442`",
which now reads "`criteria: translatedSlateCriteria({`";
and line 168 cites "`consolidate-settle.ts:424`",
which now reads "`perCallTimeoutMs,`".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader verifying each cite lands on unrelated code and must search for the right line.

### Issue 5687

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-artifact-terminals-and-renamed-keys.md:86` still names "`parseSettledArtifactV2`",
line 493 still names "`parseComparisonRowV2`",
and line 500 still says "`parseSettledArtifactV2` is the real boundary.";
neither identifier matches anything under `package/`,
while `parseSettledTwoLaneArtifact` stands at `package/translation-repair/artifact/src/corpus-run/artifact-two-lane-read.ts:295`,
and `parseComparisonRow` stands at `package/translation-repair/artifact/src/corpus-run/artifact-two-lane-read-rows.ts:146`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader greps for names that exist nowhere and must search for the current symbols.

### Issue 5688

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-wiring-measurements-and-policy-decisions.md:84` reads "faulty MORE often than the standing text:",
line 109 reads "carries the EMPTY STRING as its text:",
line 126 reads "It is bounded by the ENTRY's signal and nothing narrower.",
line 587 reads "VALIDATING THE INSTRUMENT FIRST MATTERED.",
and line 606 reads "It must NOT run while a corpus pass is alive.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The caps break rule `WR3` and leave the claims readable,
with nobody misled.

### Issue 5689

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-settled-artifact-consumers-and-what-would-ship.md:185` names "`ArtifactContestVerdictV2`" from "`corpus-run/artifact-v2-contest.ts:29`",
line 287 names "`ArtifactConsolidateShippedV2`",
line 392 names "`ArtifactLaneSelectionV2`",
and line 522 names "`parseSettledArtifactV2`";
none of those V2 spellings matches anything under `package/`,
and the current names are `ArtifactContestVerdict` and `ArtifactLaneSelection` at `package/translation-repair/lane-contest/src/corpus-run/artifact-two-lane-contest.ts:35` and `:408`,
`ArtifactConsolidateShipped` at `package/translation-repair/artifact/src/corpus-run/artifact-two-lane-consolidate.ts:71`,
and `parseSettledArtifact` at `package/translation-repair/artifact/src/artifact-v1-read.ts:281`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the old names finds nothing and must search for the current ones.

### Issue 5690

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-slices-cut-through-a-page-element.md:241` cites "`document-preparation.ts:293`",
where `package/translation-repair/adjudication/src/document-preparation.ts:293` reads "here puts it at the one place that already knows both the",
and `assertSpanContiguity` runs at line 535;
doc line 392 cites "`src/chunk-document.ts:190`",
where `package/translation-repair/slice-reading/src/chunk-document.ts:190` reads "Concrete structural description.",
and the offsets are minted at lines 278 and 279;
doc line 393 cites "`src/slice-pair.ts:76`",
where `package/translation-repair/translate-floor/src/slice-pair.ts:76` reads "const last = nonNullishOrThrow(run.at(-1,),);",
and the offsets are minted at lines 80 and 81.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking the cites lands on comments and bindings and must search for the code.

### Issue 5691

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-slices-cut-through-a-page-element.md:28` reads "refuses the fallback for a CANDIDATE,",
line 30 reads "downgrades a whole PAGE,",
line 50 reads "refused at the CANDIDATE parse,",
line 52 reads "refused at the FLOOR,",
line 608 reads "WHAT THIS DOES NOT CLAIM.",
line 620 reads "Run 7's slices were cut BEFORE the widening,",
and line 642 reads "The residual expectation is recorded and NOT yet observed.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The caps break rule `WR3` and leave the claims readable,
with nobody misled.

### Issue 5692

Verdict:
`holds`.
Evidence:
`doc/planning/translation-pipeline-redesign.md:3` reads "Written 2026-08-13 for `#70`.",
line 76 reads "recorded as `#71`.",
line 143 reads "That is the case `#69` already decided:",
line 223 reads "an aligner defect with its own fix in `#74`.",
line 357 reads "and #31's judge crosscheck was deferred all the way back in milestone three.",
and line 781 reads "`#74` corrected its scoring and its handling of asymmetric preambles.";
all still present and still pointing at unrelated issues.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The references name unrelated issues,
so a reader following one gets the wrong record.

### Issue 5693

Verdict:
`holds`.
Evidence:
`doc/planning/translation-pipeline-redesign.md:636` reads "The 60% figure comes from 10 settled entries,",
while line 595 reads "slices the editor fires on today    62   (64%)",
and line 379 reads "because the editor already runs on 64% of slices.".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The paragraph attributes a figure the document itself gives as 64 percent.

### Issue 5694

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-carena-reading-2026-09-02.md:142` reads "  REGRESSION:".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The surrounding lines carry the meaning and the caps only break rule `WR3`.

### Issue 5695

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-corpus-overlap-measurement.md:37` still names "`~/temp/agent/pre-overlap-pass-budget.log`",
as the evidence of the 2026-08-27 preflight;
the file is absent from the scratch area,
and the record carries no in-place note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited path is not there,
so a reader cannot open the preflight evidence.

### Issue 5696

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-coverage-measure.md:1` still reads "# Measuring test coverage in `module-translation-repair`",
line 93 cites "`corpus-run/editor-width-probe.ts`",
line 96 cites "`group-source-first.ts`",
line 274 cites "`nearby-window-reaches-the-models.unit.test.ts`",
and line 354 cites "`corpus-run/probe-telemetry-report.unit.test.ts`";
the files now live under `package/translation-repair/`,
`group-source-first.ts` is absent from the tree,
and no move note appears in the document.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the old package name and relative paths must search for each current file.

### Issue 5698

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-ensemble-and-naturalness.md:168` reads "`changedOutcomes` and `anyChanged` in `repair-translation.ts` miss refinement-only changes",
line 224 reads "in `repairTranslation`",
and line 226 reads "and before `changedOutcomes`";
`changedOutcomes` matches nothing under `package/`,
`anyChanged` stands at `package/translation-repair/assembly/src/repair-assemble.ts:204`,
`repairTranslation` stands at `package/translation-repair/repair/src/repair-entry.ts:74`,
and `package/translation-repair/repair/src/repair-translation.ts` holds `repairPreparedDocument`,
with no move note in the document.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader greps for an identifier that exists nowhere and must search for the current code.

### Issue 5699

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-deepseek-v41-flash-2026-09-11.md:102` still reads "and `deepseek-v41-clients-20260911.log` retain the result and spend lines.",
the log is absent from the scratch area,
and the record carries no in-place note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited path is not there,
so a reader cannot open the spend-line evidence.

### Issue 5702

Verdict:
`holds`.
Evidence:
`doc/audit/eight-entries-read-against-the-original.md:6` reads "depends on WHAT the archive got wrong rather than on anything measurable about the slice.",
line 16 reads "NO PASSAGES ARE QUOTED HERE.",
line 49 reads "THE TRANSLATE LANE CHANGED NOTHING ON EITHER SLICE:",
and line 171 reads "NEITHER LANE DOMINATES,".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The caps break rule `WR3` and leave the account readable,
with nobody misled.

### Issue 5703

Verdict:
`holds`.
Evidence:
`doc/audit/every-volume-guard-is-blind-to-one-model.md:62` reads "at the median AND at the 95th percentile,",
line 200 reads "A SECOND GAP WAS FOUND WHILE FIXING THIS ONE,",
line 217 reads "THE 1.45 HOUR FIGURE ABOVE REMAINS AN UPPER BOUND until a run emits these lines.",
line 290 reads "THE BASELINE IS EXACTLY ZERO,",
line 347 reads "### THE `qwen3.8-max` ROW IS AN ACCOUNTING ARTIFACT,
NOT A LOST ANSWER",
and line 403 reads "`qwen3.8-max` is NOT part of that prediction any more.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The caps break rule `WR3` and leave the measurements readable,
with nobody misled.
