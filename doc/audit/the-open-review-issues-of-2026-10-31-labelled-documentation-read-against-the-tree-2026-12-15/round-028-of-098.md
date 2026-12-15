# Round 028 of 098 documentation review issues with classes

This file records the reading of 20 open repository-review issues of round 028 of 098,
all labelled `documentation`,
against `origin/main` at commit `ab3492243a` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it,
and it cites no owner acceptance,
rejection or requested edits.
Each entry gives the verdict,
the present text or code that was read,
whether a real run met the state (all rest on a reader's observation),
and what is lost while the issue stays.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 3123

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-artifact-terminals-and-renamed-keys.md:15` still reads
"`#165` asked for a count before deciding whether the consolidation should buy a".
Bare references also stand at :203 (`#165`),
:204 (`#170`),
:226 (`#98`),
:277 (`#71`) and :380 (`#174`),
and neither this file nor `doc/planning/the-third-rendering.md` names the tracker.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader resolving any bare number reaches an unrelated GitHub issue,
so the document hands out a wrong destination rather than only costing a search.

### Issue 3124

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-wiring-measurements-and-policy-decisions.md:170` still reads
"`runOneEntry` calls `discardSliceCache` as soon as an entry reaches its artifact,".
At :235 the doc still reads "Every artifact parses through `parseSettledArtifactV2`.".
`runOneEntry` occurs in no TypeScript file;
`parseSettledArtifactV2` occurs only in documents;
`package/translation-repair/artifact/src/artifact-v1-read.ts:281` exports `parseSettledArtifact`.
No in-place note giving the current names stands in the document.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Following either identifier finds no function in the tree,
so the document sends a reader checking its verification claims to a name that is not there.

### Issue 3125

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-wiring-measurements-and-policy-decisions.md:158` still reads
"`#138` asks for the verification every other stage got:".
Bare anchors remain at :218 (`#165`),
:224 (`#165`),
:271 (`#164`),
:358 (`#162`),
:415 (`#167`),
:446 (`#163`),
:517 (`#71`),
:559 (`#131`),
:566 (`#163`) and :610 (`#138`),
with no tracker named in the file.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following any anchor reaches an unrelated issue,
so the document yields a wrong destination rather than only requiring a search.

### Issue 3126

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-settled-artifact-consumers-and-what-would-ship.md:145` still reads
"with `#167` and `#168`.",
:151 reads "`#66` recorded that the probe named neither damage that shipped.",
:203 reads "Filed as `#170`,",
and :391 reads "and it is pending `#175` with the owner.".
Bare `#166` references also stand at :160,
:208,
:213,
:319 and :372,
and no tracker is named.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following any anchor reaches an unrelated issue,
so the document yields a wrong destination rather than only requiring a search.

### Issue 3127

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-settled-artifact-consumers-and-what-would-ship.md:386` still reads
"A would-ship-scoped builder keeps 30 of 378 regions and deletes every region from those 33 artifacts,".
The registered decomposition at :436 to :450 still reads "all 378,",
"undecided 306,",
"displaced by the consolidation 38,",
"displaced by the contest 16,",
"survives 10,",
"displaced by the archive 8.",
and "The bounded figure is 62 of 72 on the decided artifacts.".
The number 30 occurs nowhere else in the document and no instrument is named for it.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The issue shows no verified wrong figure,
only a derivation nobody recorded,
so a reader must re-derive it or search for the missing instrument.

### Issue 3128

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-wiring-measurements-and-policy-decisions.md:103` still reads
"Six terminal states end a settlement and exactly one of them,".
`package/translation-repair/consolidate/src/consolidate-settle.ts:90-98` declares
`ConsolidationTerminal` with eight members from `'incumbent-only'` to `'consolidated'`,
and `package/translation-repair/artifact/src/corpus-run/artifact-two-lane-consolidate.ts:146-148`
adds `'slate-kept-standing'`.
The document carries no in-place note giving the current count.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document states six terminal states as present fact against eight in the union,
so a reader reconciling it with the code gets a wrong count.

### Issue 3129

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-slices-cut-through-a-page-element.md:74` still reads
"and `translate-repair.ts` records `translate-page-downgraded` beside the existing `translate-unvalidated`.".
At :78 it reads "`translate-repair.ts` already records that as `translate-unvalidated`,".
`package/translation-repair/translate-floor/src/translate-repair.ts:252` records only `translate-page-downgraded`,
and `translate-unvalidated` occurs in no source file.
No in-place note stands beside the two claims.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document names a verdict string that exists in no source file,
so a reader grepping the code for it is sent to a name that is not there.

### Issue 3130

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-slices-cut-through-a-page-element.md:17` still reads "Issue #153,".
Bare references also stand at :64 ("which is #154."),
:110 ("That makes #154 a shipping blocker for that fraction of the corpus rather than a tidiness issue,"),
:111 ("and it should be read alongside #71,"),
:135 ("So the LLM-assisted pairing of #131 was asked,"),
:178 ("The third is #90 and #100:"),
:226 ("`BlurBlock` is the content-blurring component from #49,"),
with `#153` and `#154` again at :118,
:148,
:164 and :169,
and no tracker is named.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following any anchor reaches an unrelated issue,
so the document yields a wrong destination rather than only requiring a search.

### Issue 3131

Verdict:
`holds`.
Evidence:
`doc/planning/toml-edit-resolve-duplication.md:3-5` still reads "Status:
proposal,
awaiting decision.".
The proposed variant A is present in the tree:
`package/toml-edit/core/src/resolve-block.ts:16` uses `matchTableSection`,
`package/toml-edit/core/src/resolve-document.ts:171` exports `matchTableSection` and `matchTables` is gone,
and `package/toml-edit/core/src/toml-insert-comment-after.ts:15` and
`toml-insert-comment-before.ts:12` import `segmentsEqual` from `./path-prefix.ts`.
The document carries no landed note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Consulting the document tells a reader a settled change is still awaiting decision,
so the project state it reports is wrong.

### Issue 3133

Verdict:
`holds`.
Evidence:
`doc/planning/trailing-whitespace-enforcement-layer.md:180` still reads
"Its 18 rules cover per-line layout and none reads end-of-line whitespace.".
`package/oxlint-plugin/stylistic/src/index.ts:94` registers `indentation`,
and `package/oxlint-plugin/stylistic/src/rule/` holds 19 rule files including `indentation.ts`.
The document never mentions the indentation rule.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document understates the plugin's rule count and omits its indentation rule,
so a reader auditing the plugin's coverage gets a wrong inventory.

### Issue 3134

Verdict:
`holds`.
Evidence:
`doc/planning/trailing-whitespace-enforcement-layer.md:70` still reads
"Patch attachments hold 248 such lines in 50 `*.patch` files,".
A `git grep --count --extended-regexp '^[[:blank:]]+$' origin/main -- '*.patch'` scan
over the tracked tree finds 435 such lines in 84 `*.patch` files.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The measured-state section presents the count as the tree's current state,
so a reader quoting the scope takes a stale measure as current.

### Issue 3135

Verdict:
`holds`.
Evidence:
`doc/planning/trailing-whitespace-enforcement-layer.md:184` still reads
"oxlint 1.89.0 ships 814 core rules and none of them is a trailing-whitespace rule,".
At :139 it reads "and a probe of the oxlint 1.89.0 rules table",
and at :417 "The 1.89.0 rules table has no trailing-whitespace rule to enable.".
`pnpm-workspace.yaml:156` pins `'oxlint': '>=1.97.0'`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The no-trailing-whitespace conclusion still holds,
so what the stale version costs is the probe a revisiter must repeat against the pinned release.

### Issue 3136

Verdict:
`holds`.
Evidence:
`doc/planning/translation-pipeline-redesign.md:4-5` still reads "This is a PROPOSAL.
Nothing here is decided,",
and :777 still heads "What to re-measure before building it".
`doc/decision/translation-repair-post-redesign-direction.md:5` reads "Decided 2026-09-01.",
and :17 reads "The finite redesign (Candidates A through M) is terminal:".
The planning document carries no outcome note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document presents a settled,
failed proposal as an open question,
so a reader cannot tell that its question was answered.

### Issue 3137

Verdict:
`holds`.
Evidence:
`doc/planning/translation-pipeline-redesign.md:520-521` still reads
"`translate-wire.ts` and the `translate-probe` task are committed,
called by nothing,".
`package/translation-repair/translate-floor/src/index.ts:192` re-exports from `./translate-wire.ts`,
and `translate-candidates.ts:9`,
`translator-answer-fold.ts:3` and `translate-repair.ts:35` import `TranslateReportWire` from it.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader is told the module is called by nothing when it is imported across its package,
so its wiring status is wrong.

### Issue 3138

Verdict:
`holds`.
Evidence:
`doc/planning/translation-pipeline-redesign.md:634` still reads
"and adding 117 of them is a small fraction of total traffic rather than 67% of it.",
while :652 reads "Dropping critics would remove 582 calls and add 105,".
At :629-630 the critic stage is 582 calls against the editor's 186,
which gives 291 option-B editor calls and a delta of 105,
not 117;
:611 reads "So B costs 1.56 times the editor calls,".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The section publishes two different editor deltas for the same call count,
so a reader quoting the cost gets a wrong number.

### Issue 3140

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-archive-block-review-zheermao20-letter.md:8` still reads
"the fixes it led to are queued in",
:77 reads "the decision never classified the stage.",
and :82 reads "`repairArchiveBlocks` never reads the stage's findings,".
`package/translation-repair/archive/src/archive-block-review-stage.ts:10` imports
`compositeOfDisjointRevisions` and :201 notes the writers' window (ledger B713),
while `package/translation-repair/page-check/src/corpus-run/archive-block-repair.ts:42-47`
documents the `findings` field the function now returns.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document presents landed remedies as merely queued and a gap as still open,
so its account of the tree is wrong.

### Issue 3141

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-archive-evidence-design-2026-09-10.md:566-568` still reads "Task 27 is in progress,
not complete.
The new public API is `readQualifiedArchiveNamingRevisions`.".
`doc/decision/translation-repair-provider-free-layer-teardown-2026-09-16.md:3` reads "Decision of 2026-09-16,"
and :9 reads "`cbedea357` removes 143 production modules,".
`readQualifiedArchiveNamingRevisions` occurs in no source file.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader is told an in-progress public API exists when its implementation was torn down.

### Issue 3143

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-archive-footnote-collisions-2026-09-11.md:12` still reads
"The existing policy is recorded in the translation package README's nineteenth-class account:".
`package/translation-repair/README.md` holds no nineteenth-class account;
the account stands at `package/translation-repair/doc/status-pass-path-rules-by-commit-2026-09-02-to-2026-09-16.md:397`
("the nineteenth class"),
and the citation carries no in-place note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited location no longer holds the account,
so following it yields no policy text and the reader must search elsewhere.

### Issue 3144

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-bounded-quality-termination.md:43` still reads "### settleNaturalnessCorrections,
`src/consolidation-naturalness-settle.ts` line 355".
Seven more module-relative `src/` citations stand at :57,
:67,
:76,
:83,
:91,
:101 and :219,
for example :57 "### buyConsolidationSlice recovery,
`src/consolidate-slice-buy.ts` line 198",
and none carries a move note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited paths are not there after the 2026-10-18 split,
so following them fails and costs more than the repo-wide search that follows.

### Issue 3145

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-calibration-driver-2026-09-11.md:52-53` still reads
"Proposed `AGENTS.md` clarification to `TC2`,
not applied:".
Line 56 quotes "TC2:
Test names aren't coverage.
Walk full control flow,
including post-loop recovery and delegated retry layers.".
`AGENTS.md` contains no `TC2` and holds the coverage rule `TCV` at line 1674,
and the document carries no note naming the successor.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader looking up the named rule code finds no rule in `AGENTS.md`,
so the clarification's target is misidentified.
