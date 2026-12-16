# Round 071 of 098: documentation review issues against today's tree

This file records the read of the 20 open issues labelled `documentation` in round 071 of 098
against `origin/main` of 2026-12-15,
with a verdict,
evidence,
real-run basis and loss class for each issue.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

The 20 issues have these verdicts:

- 20 have verdict `holds`.
- 0 have verdict `no longer holds`.
- 0 have verdict `cannot tell`.

## Entries

### Issue 4879

Verdict:
`holds`.
Evidence:
`doc/planning/rust-test-sidecar-enforcement.md:32` reads "Five files outside any `cfg(test)` module carry `#[test]` functions:",
lines 33 to 37 name the five fuzz files and the probe,
six paths in total,
and line 178 attributes nine test functions to the fuzz crate and five to the probe.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking the measurement must recount the six paths and resolve whether the count or the list is wrong.

### Issue 4881

Verdict:
`holds`.
Evidence:
`doc/planning/search-fetch-cli.md:107` reads "Root `mise.toml` and `mise.no-env.toml` task paths,",
while the root tracks `mise.toml` only and no `mise.no-env.toml` at `origin/main`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
An implementer following the checklist edits an untracked file and leaves the moved task paths stale.

### Issue 4882

Verdict:
`holds`.
Evidence:
`doc/planning/search-fetch-deepseek-primary.md:8` promises "Question ids (Q1 to Q13) are kept so the interview and the decision record can be traced against each other.",
while the decisions at lines 137 to 201 carry no Q2,
Q3 or Q5,
and D8,
D9 and D10 at lines 176,
181 and 187 carry no id at all.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader tracing Q2,
Q3 or Q5 through the record has no decision to follow and must search elsewhere.

### Issue 4883

Verdict:
`holds`.
Evidence:
`doc/planning/search-fetch-mcp-server.md:46` and line 78 repeat the same Q9 entry word for word,
while lines 51 and 52 head the block "Recorded without asking (policy or sibling precedent),"
and "each open for veto:",
and lines 82,
87 and 91 place the settled Q11,
Q12 and Q13 decisions under that heading.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The duplicate and misfiling let a reader treat decisions the user already settled as unilateral picks open to veto.

### Issue 4884

Verdict:
`holds`.
Evidence:
`doc/planning/search-fetch-mcp-server.md:4` reads "implemented and verified."
and line 227 reads "Complete.",
while lines 95 to 99 still read "Open frontier",
"Empty."
and "implementation waits for the user's confirmation of the shared understanding."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The open frontier tells a reader the implemented and verified work has not started and awaits confirmation.

### Issue 4885

Verdict:
`holds`.
Evidence:
`doc/planning/shared-cargo-mutants-package.md:4` reads "steps 1 to 6 executed 2026-10-29 on a branch awaiting landing,"
and line 7 reads "Step 7 is not started,",
and no branch name,
commit id or pull request appears anywhere in the file.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must search Git history for the branch and landing commit to review or check the executed steps.

### Issue 4886

Verdict:
`holds`.
Evidence:
`doc/planning/singular-dir-name-invariant.md:108` to `109` reads "Enforcement is documentation only:
two new tagged `AGENTS.md` rules,",
lines 199 to 200 read "One merged rule,
`SGD` (the user folded the planned `PNP` into it):",
and line 216 still reads "This plan doc plus the two `AGENTS.md` rules;".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must reconcile whether the second `AGENTS.md` rule is still owed or was folded into `SGD`.

### Issue 4887

Verdict:
`holds`.
Evidence:
`doc/planning/stop-hook-design-alternatives.md:72` to `75` reads "(122 records:
91 from the uncertain-language hook,
20 from the continuation hook,
10 from the trailing-question check).",
whose three parts total 121.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking the recount must resolve whether a fourth source is missing or one count is stale.

### Issue 4888

Verdict:
`holds`.
Evidence:
`doc/planning/slint-ide-implementation.md:71`,
`100` and `103` mark in-file find,
measured runtime languages and project-write confinement as done,
while the next action at line 432 says "In-file find is being implemented" and lines 435 to 437 call the runtime inventory and write confinement "in progress".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader resuming from the next action repeats three finished items and must search for the current state.

### Issue 4889

Verdict:
`holds`.
Evidence:
`doc/planning/slint-ide-soft-wrap.md:384` to `388` still reads "The guards `caret-room`,
`find-match-visual-rows`,
and `underline-visual-row` replace `caret-room`,
`horizontal-tile`,
and `scroll-extent`;".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A maintainer must read the guard code to learn which assertion survived and which was retired.

### Issue 4890

Verdict:
`holds`.
Evidence:
`doc/planning/slint-ide-write-confinement.md:13` and `15` read "It proposes one launch shape and ranks the alternatives."
and "The proposal is not adopted until the coordinator accepts it.",
while line 1149 records "The coordinating session adopted the bubblewrap launch shape",
and `doc/planning/slint-ide-implementation.md:107` calls the shape "the default on `main` since 2026-10-05".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The status paragraph tells a reader confinement is unadopted although the document and implementation record say it ships by default.

### Issue 4891

Verdict:
`holds`.
Evidence:
`doc/planning/task-slice-comparison.md:17` reads "(pnpm 12.16,"
while line 40 reads "pnpm 12.16.1:".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader comparing the pilot against the status line must check whether two pnpm releases were measured.

### Issue 4892

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-band-pair-runs-8-and-9-and-wiring-blockers.md:219` and `220` give 11 slices for run 8 and 9 for run 9,
lines 307 and 354 give all 24 shipped consolidations,
line 321 says "seven of 12 in run 9",
and line 373 gives 11 real consolidations in run 8 and 9 in run 9.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Rates and the band are quoted over populations of 20,
23 or 24,
so a reader derives a wrong denominator.

### Issue 4894

Verdict:
`holds`.
Evidence:
`doc/planning/teaching-skill-decision-outline.md:236` to `241` requires a ledger that includes "a working Promise reference with an unhandled learner error",
while `doc/planning/teaching-skill-outline-replay.md:170` holds "Complete reference with no independent learner task" and line 189 holds "Identical Waiting displays from different learner programs",
with no section for a working reference with an unhandled learner error.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader applying the gate must search the ledger for a missing case and reconcile the extra unnamed one.

### Issue 4896

Verdict:
`holds`.
Evidence:
`doc/planning/task-slice-pants-migration.md:104` cites "The naming convention at `mise.toml:624-625`",
line 225 cites "`file-enforcer.config.ts:691` `generateMiseToml`",
and line 397 asks whether the generator extends `file-enforcer.config.ts`;
the tree tracks `file-enforcer.config.jsonc` (383 lines) and no `file-enforcer.config.ts`,
`generateMiseToml` appears in no TypeScript file,
and `mise.toml:624` and `625` are task-template setup for `lint:types`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
An implementer following the plan cites a config file and function that do not exist and a stale `mise.toml` location.

### Issue 4897

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-carena-reading-2026-09-02.md:46` to `51` classifies 15 lane-won,
3 settled neither and 3 uncontested slices,
which is 21,
while line 14 reports `slices=22` and the comparison at lines 54 to 57 sums to 22.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must find which of the 22 slices is unclassified and whether the per-lane split is short.

### Issue 4898

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-calibration-driver-2026-09-11.md:153` to `159` enumerates ten controls,
while line 165 reads "records all eleven passing positive and negative cases.".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader counting the controls gets ten and must resolve whether a case is missing or the total is wrong.

### Issue 4899

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-interface-candidates-h-j.md:280` to `281` states a 32,000-token answer bound lowered only by model or caller cap,
line 405 applies a 32,000-token project cap where the model maximum is higher,
line 401 gives Qwen's maximum as 128,000,
while lines 444 and 450 record Qwen replies of 59,438 and 47,553 output tokens,
and lines 446 and 452 show Kimi stopping at exactly 16,000.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader relying on the stated transport bound gets a cap contradicted by the same document's admitted run records.

### Issue 4900

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-coverage-measure.md:158` to `163` heads "Uncovered and still open:"
with `unchangedChunkOutcome`'s attributions,
non-translation votes and their standing,
while lines 366 to 368 say "Seventy-three branches measured by mutation across nineteen tiers.
Nineteen came back uncovered and all nineteen are now closed by a case,",
with no commit named for those three.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record claims complete closure while three branches stay listed as open,
so a reader gets a wrong coverage state.

### Issue 4901

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-open-decisions-straggler-window-length.md:15` and `19` give arm A 6 cut voices and unchanged arm A2 8 cut voices,
lines 68 and 69 give arm B 302 heard of 312 and 7 cut,
while `doc/planning/translation-repair-open-decisions-calibration-slice-overlap.md:19` records arm A at 304 of 312,
which is 8 lost.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cut counts disagree with the heard totals,
so a reader derives a wrong loss baseline for the adopted option D comparison.
