# Review of the documentation issues of round 031 of 098

Note 2026-12-15T19:44:05-05:00:
`package/hall-monitor/daemon` is now `package-paused/hall-monitor/daemon`
(paused 2026-11-16).

This file records the verdict and the lost-while-it-stays class for the twenty open review issues of round 031 of 098,
labelled `documentation`,
read against `origin/main` at commit `b87ee88560d92dbdfa008ccc16e43d6927376950` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.

What was done:
the issue texts in `<a path under the home folder>` were compared with the named files at `origin/main`,
and each issue's own rule references were weighed against the present text.
What is open:
no other session has reviewed these verdicts or classes,
and no change to any document was made.
All twenty issues carry `Comments: 0`,
so no GitHub issue comment was read.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 3197

Verdict:
`holds`.
Evidence:
`doc/planning/critic-attribution.md:105` still reads "Built in `runCriticStage` inside the resolution loop at `repair-stages.ts:181-197`,",
while `package/translation-repair/repair/src/repair-stages.ts:189` is the `gatherStageVoices` call.
Line 114 reads "and `repair-stages.ts:153` maps it to `voice.value`,",
while line 153 is `neighbouringSourceText` and `voice.value` is at line 211.
Lines 194-196 read "bumping `SLICE_CACHE_VERSION` (`repair-translation.ts:85`,
currently 9)",
while `package/translation-repair/repair/src/repair-translation.ts` holds no `SLICE_CACHE_VERSION` and the constant stands at `package/translation-repair/repair/src/repair-slice-key.ts:751` as 49.
Line 201 reads "`corpus-pass.ts:566` discards an entry's slice cache the moment the entry settles,",
while `package/translation-repair/corpus-pass/src/corpus-run/corpus-pass.ts` has 179 lines.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the bare-filename citations lands on unrelated code or lines that do not exist and must search the packages for the present locations and values.

### Issue 3198

Verdict:
`holds`.
Evidence:
`doc/planning/depot-admission-ledger.md:121` still reads "Its two attempts are recorded in the ledger.",
and line 126 reads "Thirteen paid native attempts were admitted across twelve allocations,".
`doc/planning/depot-admission-ledger.json` holds 13 attempt records today,
and no note qualifies the earlier "two attempts" sentence.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
An auditor reading the admission record is told two attempts where the ledger records thirteen,
so the accounting figure the document states is wrong.

### Issue 3199

Verdict:
`holds`.
Evidence:
`doc/planning/depot-cache-trust-scope-research.md:93` still reads "The twelve original ZIPs and their source/API bodies remain in the linked source archive.".
A search of the whole file for "zip",
"archive" and "linked" matches only that line,
so the document introduces neither the ZIPs nor a linked source archive anywhere else.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The dangling reference sits in the cleanup note of a withdrawn plan;
a reader cannot resolve it,
and nobody is misled into an action or a wrong result.

### Issue 3200

Verdict:
`holds`.
Evidence:
`doc/planning/depot-cache-trust-scope-research.md:101-102` reads "The observed Depot job intervals total `25` seconds,"
and "giving an elapsed list-compute proxy of `USD 0.0025`.".
Line 26 reads "The uniform two-CPU reference proxy is `6 × 2 × USD 0.006 = USD 0.072`.",
under which 25 seconds of two CPUs is USD 0.005,
and the document nowhere defines list-compute as a one-CPU metric.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader accounting the experiment from the document gets a proxy half the value its own stated two-CPU rate gives,
with no stated reason for the difference.

### Issue 3201

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/selection.ts:115` still reads "sessionsFor({ only:
'',
},);
// all six",
while line 22 defines eight session names including `'states'`.
The module doc at lines 4-6 enumerates the wide,
narrow,
dialog,
Auto-play,
Text size,
quit and visual sessions and omits the `states` session.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The comment and module summary miscount the sessions,
while `sessionsFor` returns all eight defined names,
so no caller or user gets a wrong result.

### Issue 3208

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/run.ts:485` removes `base` only after `writeReport` at line 479,
so a `CheckFailureError` or `SafetyStopError` thrown by `runSessions` at line 468 skips the removal.
Lines 370-372 document "CheckFailureError when a precondition fails or a session cannot start" and "SafetyStopError when the app plays anywhere but the private sink;
the scratch directory is kept for inspection",
naming only the safety stop as keeping the directory.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The doc tells an operator only a safety stop keeps the scratch directory,
while every failure path keeps it,
so the documented cleanup behavior is wrong.

### Issue 3220

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/conditions.ts:232` still reads "The fields that must not move while bare keys are typed into the Search field."
and line 243 declares `export function searchFieldsWatched(state: UiState,): readonly unknown[] {`.
`package/music-player/desktop-e2e/src/wide-settings.ts:255` still sets `watch: searchFieldsWatched,` for the template field typed by `FIELD_BARE_KEYS` at line 64,
and `wide-search.ts:233` sets `watch: searchFieldsWatched,` for Search.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A name and TSDoc that understate a helper's second call site are a naming and documentation matter;
both checks still watch the fields the code lists.

### Issue 3224

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/ring-session.ts:127` still reads "A point at the bottom right corner of the window,
where nothing is,
so no hover layer shows anywhere.",
and line 211 still sends `await session.ok(\`move ${IDLE_POINTER.x} ${IDLE_POINTER.y}\`,);`.
`package/music-player/desktop-e2e/src/control.ts:317` still sends `await ok('move 2 2',);` inside `shot`, which `ringOff` calls at `ring-session.ts:213`.
Real run: `a reader's observation`. Lost while it stays: `nothing a user meets`.
The manual move is overridden before every capture and both compared images are taken the same way,
so the comment describes no lost result and the ring diff stays fair.

### Issue 3233

Verdict:
`holds`.
Evidence:
`package/hall-monitor/daemon/README.md:77` still reads "adjust the `Bun.spawn` call in the same file to invoke `llama-server` directly.".
`package/hall-monitor/daemon/src/analyze/llama.ts:3` imports `spawn as cpSpawn` from `node:child_process` and calls `cpSpawn` at line 252,
and nothing in the package uses `Bun.spawn`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the setup step looks for a `Bun.spawn` call that is not in the file;
the spawn to adjust for direct `llama-server` use is the `node:child_process` call at line 252.

### Issue 3237

Verdict:
`holds`.
Evidence:
`doc/audit/agents-md-machine-parsability-2026-10-31.md:23-24` still reads "The one machine gate that reads the file" and "(`monochromatic-lint`'s markdown rules) currently fails on it at one line.".
Lines 238-240 record "The 2026-10-31 question adopted only the `AGENTS.md:673` repair" "(landed as commit `caf7665d40`,"
"issue #1820),",
and `mise exec -- monochromatic-lint --config monochromatic-lint.config.jsonc AGENTS.md` exits 0 on the present tree.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The verdict asserts a gate currently fails while the tree passes and the same file records the repair landed,
so a reader of the verdict gets a false current state.

### Issue 3238

Verdict:
`holds`.
Evidence:
`doc/audit/agents-md-machine-parsability-2026-10-31.md:13` still reads "A small state machine extracts all 232 rules with zero ambiguity,",
lines 44-45 read "232 rules,"
and "232 unique codes,",
and line 30 reads "run 2026-10-31 over `AGENTS.md` at 1627 lines and 37506 bytes.".
Today `AGENTS.md` has 2123 lines and 304 column-0 codes,
and the document carries no note that later commits changed the totals.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The numbers are explicitly dated measurements of 2026-10-31 named in the title,
so the record stays true of its moment and misleads no one who acts on it.

### Issue 3239

Verdict:
`holds`.
Evidence:
`doc/audit/an-archive-rebuilt-from-the-ledger-is-not-the-archive.md` still uses ALL-CAPS emphasis,
for example line 10 "decides whether the pipeline ADDED a repetition",
line 19 "It covers only the SLICED regions."
and line 116 "So the gate's single FAULT is a false alarm,".
Caps pseudo-headings still stand,
for example line 164 "THE PROBLEM:",
line 232 "THE ATTRIBUTION CAVEAT STILL APPLIES.",
line 274 "WHAT THIS CORRECTS:",
line 309 "POSITIVE CONTROL FIRST,"
and line 420 "DOES:".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The violations are emphasis style and pseudo-heading form under `WR3` and `MD6`;
they change no result a reader acts on.

### Issue 3240

Verdict:
`holds`.
Evidence:
`doc/audit/chain-flatten-skewed-tree.md:135` still reads "The regression test exercises `chainBreakOffsets`",
while the symbol is `chainBreaks` at `package/oxlint-plugin/stylistic/src/utility/chain-flatten.ts:534` and the test at `oxlint-stylistic.unit.test.ts:798` calls `chainBreaks`;
`chainBreakOffsets` matches nothing else in the tree.
Line 99 reads "That audit's \"leave alone\" criterion (lines 58 to 63) lists \"AST\" as exempt,",
while `doc/audit/regex-replacement-perf.md:90` starts "Leave alone (not the target;"
and lines 58-63 are its Runtime target section.
Lines 40 and 149 name the "\"Simplification progression\" rule in `AGENTS.md`",
while `AGENTS.md:1206` has the heading "### Simplification",
the phrase matches nothing,
and the sharpened text sits in rule `ITR` at line 1225.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who greps the doc's verification anchor or follows its line pointer must search the tree for the renamed symbol,
the current line range and the rule that now carries the text.

### Issue 3241

Verdict:
`holds`.
Evidence:
`doc/audit/coding-harness-dependency-maintenance.md:7-8` still reads "Last updated:"
and "2026-06-24.",
and lines 17-20 read "This file is the live handover for continuing the audit.",
"Update it whenever evidence,",
"conclusions,"
and "or next steps change.".
Line 360 says "None for this audit pass unless the user asks for a full vulnerability scan or lockfile freshness audit.".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader deciding from the header whether work remains must read on to the Outstanding work section to learn that the audit pass is finished.

### Issue 3242

Verdict:
`holds`.
Evidence:
`doc/audit/coding-harness-dependency-maintenance.md:122` still reads "A local Python scan of cloned manifests counted dependency spec styles."
and names no script path and no command.
Other evidence in the same document names its source,
such as the path at line 47 and the commands at lines 58,
183 and 213.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who wants to check or repeat the quantified counts must rewrite the scan by hand because the document names neither the script nor the command that produced them.

### Issue 3244

Verdict:
`holds`.
Evidence:
`doc/audit/corpus-text-reached-a-public-repository.md:69` still reads "An unauthenticated request to `https://api.github.com/repos/Aquaticat/Monochromatic` answers 200,"
and carries no in-place note of the renamed organization.
The tree names the current owner as `Aquaticats` at `README.md:176` and `.github/workflows/site-publish.yml:279`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The URL still answers 200 through GitHub's redirect and the document's claim stands;
only the `WR6` in-place note is missing,
so no reader gets a wrong result.

### Issue 3245

Verdict:
`holds`.
Evidence:
`doc/audit/corpus-text-reached-a-public-repository.md:80` still reads "NONE OF THESE FILES ARE ON `origin/main`.",
and lines 83-84 read "the exposure is a working branch that has never been merged,"
and "so rewriting it destroys no shared history.".
All fifteen paths listed at lines 25-54 exist under `origin/main`,
verified with `git cat-file -e origin/main:<path>` for each.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document tells a reader the exposure is confined to an unmerged branch and remediation is cheap,
while all fifteen files are tracked on main,
so a treatment decision based on it is wrong.

### Issue 3247

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/README.md:3` still reads "This troubleshooting guide has been organized into focused categories for easier navigation and maintenance.".
Measured today,
the file links 86 of the 1230 tracked `doc/troubleshooting/*.md` files;
1144 are not linked from the index and 963 are linked from no document in the family.
The sampled orphans named in the issue still exist,
for example `acm-list-certificates-key-type-default.md` and `agent-browser-eagain.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader looking up one of the unlisted troubleshooting documents cannot find it through the index and must search the folder instead.

### Issue 3248

Verdict:
`holds`.
Evidence:
`doc/audit/README.md:397-398` still reads "Remaining dependencies to audit,"
and "ordered by priority.",
and the queue still lists the entries the issue names,
including line 443 "- [ ] TODS".
Ten listed names still match no dependency in `pnpm-lock.yaml` or a package manifest:
preact,
preact-render-to-string,
TODS,
istanbul-lib-report,
remark-github-blockquote-alert,
rehype-preset-minify,
rehype-stringify,
to-vfile,
vue and vue-tsc,
the last only an optional peer of `rolldown-plugin-dts` in the lock.
Four of the issue's fourteen names returned to the catalog and a package manifest since the issue:
safe-stringify,
serialize-error,
the-new-css-reset and @total-typescript/ts-reset.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
An auditor working the queue must check and discard entries that are not dependencies and cannot resolve TODS to any package name.

### Issue 3249

Verdict:
`holds`.
Evidence:
`doc/audit/README.md:400` still reads "### Tier 1:
High Risk (server frameworks,
untrusted input processing)" and line 402 immediately follows with "### Tier 2:
Medium Risk (build pipeline,
data transformation)",
with no items under Tier 1.
Line 404 still queues "- [ ] rehype-* / remark-* / unified (content pipeline)" under Tier 2 while Tier 3 lists remark-github-blockquote-alert at line 473,
remark-sectionize at 474,
rehype-slug-custom-id at 475,
rehype-autolink-headings at 476,
rehype-preset-minify at 477,
rehype-parse at 478,
rehype-stringify at 479 and to-vfile at 480.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
An empty tier heading and a duplicate tier classification of the same packages are layout and duplicate defects in a queue;
every individual package still has its own entry and no reader is blocked from auditing it.
