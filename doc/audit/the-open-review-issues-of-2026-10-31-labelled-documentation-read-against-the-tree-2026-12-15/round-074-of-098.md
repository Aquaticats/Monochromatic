This file records verdicts and loss classes for the twenty open review issues of round 074 of 098 labelled documentation,
read against `origin/main` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 4943

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-writer-unit-scope-2026-09-11-whole-parent-scope-design-and-production-envelope.md:93` reads "The windward parent covers source offsets 2069 to 2988 and target offsets 11101 to 13840."
`doc/planning/translation-repair-writer-unit-scope-2026-09-11-prepared-parent-integration-and-pool-prototype.md:81` gives heading source 2069 to 2079 and target 11101 to 11126,
`:82` gives body source 2081 to 2419 and target 11128 to 12232,
and `:85` reads "Every source and target parent node appears exactly once across the prepared outputs."
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must compare the design record with the control recipe to learn which extent the control actually covers.

### Issue 4944

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-writer-unit-scope-2026-09-11-attempt-namespace-initializer.md:42` reads "R2 passes every verification phase under Node 26.8.2."
`:139` reads "R3 nevertheless shows Node `26.7.0` in the actual failing Mise task children."
`:146` reads "R4 pins `MISE_NODE_VERSION=26.8.2` for the experiment"
and `doc/planning/translation-repair-writer-unit-scope-2026-09-11-receipt-data-and-occurrence-implementation.md:80` reads "R3 remains recorded under Node 26.7.0."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record credits R2 with a runtime pinned only at R4,
so a reader relying on the runtime attribution gets a wrong result.

### Issue 4945

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-writer-unit-scope-2026-09-11-root-scope-and-frozen-selection-ingestion.md:18` reads "The nine definition parents still add exactly five dependencies."
`doc/planning/translation-repair-writer-unit-scope-2026-09-11-closure-census-and-frozen-parent-control.md:55` through `:60` lists five added definition parents and reads "The union has 45 parents,"
while `:66` reads "Xing's source definition nodes `block/236` through `block/244` are unaligned."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record turns nine source definition nodes into nine parents against the five parents its cited census adds,
so a reader reconciling the 45-parent union gets a wrong count.

### Issue 4946

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-writer-unit-scope-2026-09-11.md:3` reads "Abandoned on 2026-09-16."
and `:11` reads "This record stays as history of what was tried and why it was set aside."
Each sub-file carries the shared Part-of line,
for example `doc/planning/translation-repair-writer-unit-scope-2026-09-11-current-evidence-qualification-checkpoint.md:9`,
with no abandonment status,
and that sub-file's `:14` reads "Task 41 is active."
`doc/planning/translation-repair-writer-unit-scope-2026-09-11-producer-input-runner-final-verification.md:120` reads "Task47's current-artifact verification is complete subject to final documentation checks."
The record holds thirteen sub-files today and none repeats the abandoned status.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who lands on a sub-file sees the task described as active or complete without learning the chain was abandoned,
so gets a wrong status.

### Issue 4947

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-writer-unit-scope-2026-09-11-whole-parent-scope-design-and-production-envelope.md:109` reads "Mio12's actual recorded preparation has median 87 and maximum 390 across its seventeen slices."
`doc/planning/translation-repair-writer-unit-scope-2026-09-11-policy-eligible-population-2026-09-12.md:86` reads "`Mio` parent 0's forward-summary coverage/context requirement,"
and `doc/planning/translation-repair-writer-unit-scope-2026-09-11-native-root-inputs-owner-and-boundary-proof.md:42` reads "`Mio#0` remains open and no provider or fetch request occurs."
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must cross-check the other records to learn whether Mio12 means Mio parent 0 or Mio#12.

### Issue 4948

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-writer-unit-scope-2026-09-11-current-evidence-qualification-checkpoint.md:110` names `~/temp/agent/translation-repair-qualified-guard-20260912`,
`doc/planning/translation-repair-writer-unit-scope-2026-09-11-pairing-evidence-interface-and-identity-verification.md:95` names `~/temp/agent/pairing-guard-mutations-20260911.out`,
`doc/planning/translation-repair-writer-unit-scope-2026-09-11-scope-mismatch-evidence-and-source-eligibility.md:66` names `~/temp/agent/writer-prototype-original-eligibility-20260911.out`,
and `doc/planning/translation-repair-writer-unit-scope-2026-09-11.md:217` names `~/temp/agent/v41-writer-sample-reading-20260911.out`.
The absolute form appears at `doc/planning/translation-repair-writer-unit-scope-2026-09-11-native-root-inputs-owner-and-boundary-proof.md:27` as `<a path under the home folder>`,
at `doc/planning/translation-repair-writer-unit-scope-2026-09-11-root-scope-and-frozen-selection-ingestion.md:245` as `<a path under the home folder>`,
and at `doc/planning/translation-repair-writer-unit-scope-2026-09-11-sealed-runtime-dependency-closure.md:135` as `<a path under the home folder>`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must confirm both spellings name one home folder before trusting a copied proof path.

### Issue 4949

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-writer-unit-scope-2026-09-11.md:188` names `corpus-run/pass-prepare.ts:201`,
`:189` reads "then `:206` calls the deterministic relabel once,"
and `:190` reads "and `:219` conditionally prepares over its result."
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must find the file named on line 188 or guess it to resolve `:206` and `:219`.

### Issue 4950

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-xiept2-reading-2026-09-03.md:125` through `:135` gives the repair lane as 140 strings,
50 repair-not-applicable,
34 refine-skipped,
9 refine-skip block,
8 block-pairing counts,
6 each of editor candidates,
envelope select,
chunk select and duplicate-issue merges,
2 voices lost,
and 2 rosters incomplete,
which add to 129.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The printed breakdown adds to 129 against the stated 140,
so a reader reconciling the artifact's strings gets a wrong census.

### Issue 4952

Verdict:
`holds`.
Evidence:
`doc/planning/unified-linter.md:291` reads "No rule can be suppressed:"
and `:292` reads "there are no directive comments."
`:599` still lists "Directive comments of any kind,"
under `:591` "## Deferred until a consumer exists".
`doc/planning/unified-linter-coverage-ledger.md:338` reads "Built 2026-10-18 (merge `6808166dfd`) as `monochromatic-lint-disable` and siblings:"
and `:342` points to the package README section "Inline directives".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader planning against the design is told no suppression exists although the linter ships inline directives,
so gets a wrong answer about an available capability.

### Issue 4953

Verdict:
`holds`.
Evidence:
`doc/planning/wire-the-heading-aligner-unwired-modules-and-the-size-of-the-change.md:22` gives the counts `155 source modules, 146 reachable, 8 unreachable`.
`:24` through `:31` name eight unreachable modules,
and `:34` reads "Four are pure re-export layers and are fine."
The figures leave one module unaccounted for because 155 minus 8 is 147 while the reachable figure is 146.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The stated total and subtotals contradict each other by one module and name no ninth module,
so a reader gets a wrong census.

### Issue 4954

Verdict:
`holds`.
Evidence:
`doc/planning/wall-clock-bound-test-remedies.md:48` reads "The inventory is seven real-elapsed upper-bound assertions in five files."
`:113` gives the scope `Five test-site remedies (work items 2 to 6 in this plan)`,
Work items 2 to 6 at `:173`,
`:226`,
`:268`,
`:299` and `:326` name the describe concurrency proof,
two logger tests,
gh-process cancellation,
the mvm bound and the wg-quicker parse,
six assertions in five files,
with no bash-poke site.
`doc/planning/wall-clock-bound-test-remedies-review.md:46` reads "The inventory is seven assertions in six files,"
and `doc/planning/wall-clock-bound-test-remedies-refinement.md:83` names the missed bash-poke site.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The plan's scope covers six assertions in five files under a seven-assertion inventory,
so a reader following it omits the unnamed seventh site.

### Issue 4955

Verdict:
`holds`.
Evidence:
`doc/planning/wall-clock-bound-test-remedies.md:43` cites `mise.toml:571`
and `:66` cites `mise.toml:669`.
`doc/planning/wall-clock-bound-test-remedies-review.md:410` reads "The description is at line 663 and the glob filter at line 683;"
and `doc/planning/wall-clock-bound-test-remedies-refinement.md:99` repeats `mise.toml:663` and `:683`.
In `mise.toml`,
line 571 is a `readFileSync` inside `declaresTestTask`,
line 669 is blank,
line 663 is an `execFileSync('mise', ...)` call,
and line 683 is `{{vars.run_chromapm}}`.
The description now stands at `mise.toml:541`,
the `.expensive.` glob filter at `mise.toml:583`,
and the `availableParallelism` quota check at `mise.toml:385`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader opening each cited line finds unrelated code and must search the task templates for the intended text.

### Issue 4956

Verdict:
`holds`.
Evidence:
`doc/planning/wire-the-heading-aligner.md:49` reads "The derivability probe is the OTHER unwired feature,"
`:50` reads "and it is blocked on nothing."
and `:53` reads "so it can be decided on its own and is the cheaper of the two to act on."
`doc/planning/wire-the-heading-aligner-derivability-probe-and-block-count-gap.md:69` reads "The strict and lenient rates sit 3.7 points apart,"
`:79` reads "Wiring an ensemble fan-out to move a single seed is a poor return,"
and `:80` reads "and this half of `#74` should be deferred rather than acted on."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The index recommends acting on the derivability probe while the owning part defers it,
so a reader following the first recommendation takes an action its own record withdraws.

### Issue 4957

Verdict:
`holds`.
Evidence:
`doc/planning/wire-the-heading-aligner-the-finding-options-and-ranking.md:34` reads "`XingZ60` carries 14 source headings against 12 target headings,"
and `:37` through `:38` introduce the production block as "What the production path produces today,
after merging source sections 0 through 1 and 2 through 3 into the first two pairs:".
The production block at `:41` through `:47` has seven rows with one source heading per row and no merged source cell,
while the aligner block at `:53` through `:66` has fourteen rows and five target headings absent from the production block.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The production block omits five target headings and the merged source cells its caption promises,
so a reader comparing the two blocks gets a wrong picture of the production path.

### Issue 4958

Verdict:
`holds`.
Evidence:
`doc/planning/workflow-shell-line-limit.md:30` reads "They contain 142 `run: |` blocks."
`:148` reads "- 230 `run:` steps in total;"
`:163` reads "147 block literal (`|`) and 86 plain single-line."
and `:341` reads "and the 5 steps of the composite action are in scope."
The two form counts add to 233 against 230 steps,
while the 142 block count covers the workflows alone and the 147 block count covers the workflows and the composite action.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The form counts add to 233 against a 230-step total while the block counts cover different populations,
so a reader gets a wrong census.

### Issue 4959

Verdict:
`holds`.
Evidence:
`doc/planning/wall-clock-bound-test-remedies-refinement.md:41` gives item 5 (mvm) as dropping the bound for a marker observation,
and `:44` gives item 6 (wg-quicker) as not being documentation-only.
The revised work items number the same work at `:246` as `### 8. mvm marker observation`
and at `:275` as `### 10. wg-quicker complexity`.
Inside revised work item 3,
`:176` reads "item 3 can land first with its own fixture."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The change list numbers items 5 and 6 while the revised work items and dependency sections number the same work 8 and 10,
so a reader following the change list lands on the wrong items.

### Issue 4960

Verdict:
`holds`.
Evidence:
`doc/planning/when-an-image-reading-makes-no-sense.md:39` reads "A reading is used only when every clause holds."
The numbered sections are One at `:42`,
Two at `:48`,
Three at `:60`,
Four at `:88` has the heading `### Four: what this replaced, and why`,
Five at `:126`
and Six at `:144`.
Section Four at `:88` through `:124` records the withdrawn anchor-overlap clause and the measurement that withdrew it,
and states no test a reading must pass.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking a reading against the numbered clauses spends section four establishing nothing before reaching the clauses that test it.

### Issue 4970

Verdict:
`holds`.
Evidence:
`package/electron-infra/core/src/wayland-state.ts:197` reads " @mutates expected - `JSON.stringify` may invoke record accessors or proxy traps when timeout is reported."
`package/electron-infra/core/src/wayland-test.ts:120` reads " @mutates step - `JSON.stringify` may invoke accessors or proxy traps on expected state when timeout is reported."
and `:205` reads " @mutates steps - `JSON.stringify` may invoke accessors or proxy traps on foreign expected state."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The published TSDoc tags declare a mutation of `expected`,
`step` and `steps` that the functions never perform,
so a reader relying on the contract gets a wrong result.

### Issue 4982

Verdict:
`holds`.
Evidence:
`package/file-manager/app/src/pane.rs:11` reads `//!  Real previews come with the thumbnail milestone.`
while `:287` through `:292` in `build_preview_body` branches on `is_image`,
builds a `Picture` and calls `thumbs.request(path, &picture)`.
The module doc at `:257` also reads "images get a real decoded preview from the bounded cache;"
and `:379` still reads "cheap glyph per kind until the thumbnail milestone adds per-file previews."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The module doc presents decoded previews as future work although `build_preview_body` already requests thumbnails,
so a reader gets a wrong state of the feature.

### Issue 4986

Verdict:
`holds`.
Evidence:
`package/file-manager/app/src/types.rs:97` reads "the generation lets a newer read supersede a stale snapshot without the UI confusing the two."
`package/file-manager/app/src/strip.rs:252` reads "///  newer reads supersede stale snapshots;"
above `next_generation` at `:254`,
and `package/file-manager/app/src/fs.rs:45` through `:48` takes `generation` and stores it in the snapshot.
Reads and greps of `package/file-manager/app/src` find no comparison of generations anywhere.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The type doc says a newer read supersedes a stale snapshot although no code compares generations,
so a reader relying on that protection gets a wrong result.
