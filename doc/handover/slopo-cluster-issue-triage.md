# Handover: slopo cluster report to GitHub issue triage

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

> References below this note that no longer resolve in the tree.
> Each entry gives the value that identifier has now:
> `package/module/logger/src/create-logger.unit.test.js` is now
> `package/logger/core/src/create-logger.unit.test.ts` (2026-10-29 `592d78b143`).

> Moved 2026-10-29 by the generic package category elimination
> (`doc/planning/generic-category-elimination.md`);
> paths and names below this note are historical:
> `package/webapp-productivity/done` is now `package/done/app`;
> `package/dev-script/vm-builder` is now `package/vm-builder/cli`;
> `package/dev-script/task-util` is now `package/monorepo-task/core-exec`;
> `package/desktop-app/ide` is now `package/ide/app`.

> Moved 2026-10-29 by the generic package category elimination
> (`doc/planning/generic-category-elimination.md`);
> paths and names below this note are historical:
> `package/dev-script/file-enforcer` is now `package/file-enforcer/core`;
> `package/module/test-diagnostic` is now `package/test-harness/core-diagnostic`;
> `package/module/numeric-format` is now `package/numeric-format/core`;
> `package/module/caught-value` is now `package/caught-value/core`;
> `package/module/i18n-compose` is now `package/i18n-compose/core`;
> `package/module/hyperscript` is now `package/hyperscript/core`;
> `package/module/test-expect` is now `package/test-harness/core-expect`;
> `package/module/toml-edit` is now `package/toml-edit/core`;
> `package/module/or-throw` is now `package/or-throw/core`;
> `package/module/fs-path` is now `package/fs-path/core`;
> `package/module/logger` is now `package/logger/core`;
> `package/module/throws` is now `package/throws/core`.

> Moved 2026-10-29 by the generic package category elimination
> (`doc/planning/generic-category-elimination.md`);
> paths and names below this note are historical:
> `package/rust-module/forbidden-regex` is now `package/forbidden-strings/core`;
> `package/cli/mvm` is now `package/mvm/cli`;
> `package/cli/wg-quicker` is now `package/wg/cli-quicker`.

## Task (user instructions, verbatim intent)

1.  Look through every cluster in `.slopo.local.dir/` and open GitHub issues per suggested action.
2.  Do not fan out one agent per cluster:
    some clusters must be considered together.
3.  Do not stop until enough issues exist to cover all clusters.
4.  Issue count is explicitly the agent's call ("I don't care about how many issues you eventually open").
5.  Adding exclusion patterns is not an acceptable answer for `package/music-player/design/**`;
    `.gitignore` already exempts enough patterns.
    Find the real remediation instead.
6.  When more than one action is equally valid after thorough investigation,
    name the uncertainty and
    list every competing action with full detail in the issue body so a stronger model or a human can decide.
7.  Auto-compact is on:
    write and keep updating this handover.
8.  Look into **every cluster in detail**;
    the handover plus auto-compact make a long grind acceptable.
9.  Do not edit `AGENTS.md` for now.

## Facts measured (re-verify before trusting)

- Tool:
  slopo `0.8.0` (mise `pipx:slopo`),
  config `slopo.conf.yaml`,
  embedding model `voyage/voyage-code-4`,
  `body_node_count_threshold: 13`.
- Report:
  `.slopo.local.dir/` = `index.md` + `index.db` + `cluster-0001.md` … `cluster-1008.md`
  (generated 2026-10-07 22:36).
- Parsed totals:
  **1008 clusters,
  4377 code units,
  999 distinct files**.
- Parser validated against `index.md`:
  hash,
  score,
  unit count,
  and unique-file count match for all 1008 clusters (0 mismatches).
- `slopo.ignore.txt` holds 55 previously dismissed hashes;
  **none** appears in the current report
  (intersection = 0),
  so all 1008 clusters are unreviewed or re-surfaced.
- Unit-count distribution:
  798 clusters have 2 units,
  96 have 3,
  43 have 4,
  tail runs to 34,
  36,
  79,
  109,
  1439 units.
- Language mix per cluster:
  ts 613,
  js 199,
  rust 142,
  js+ts 49,
  kotlin 4,
  kotlin+rust 1.
- 190 clusters are confined to a single file;
  642 to a single package.
- Repo `.gitignore:57` has a blanket `*.js` rule,
  so every `.js` in the report is untracked build output.
  Negation precedent exists at `.gitignore:226-229` (KWin `main.js`).
- Existing open dedup issues (avoid duplicating them):
  #42,
  #50,
  #71,
  #118.
  Titles use `refactor(<scope>): …`.
- Issue body format used in this repo (see #71 and #50):
  `> *This was generated by AI during triage.*`,
  then `## Agent Brief` with `**Category:**`,
  `**Summary:**`,
  `**Current behavior:**`,
  `**Desired behavior:**`,
  `**Acceptance criteria:**` checkboxes,
  `**Out of scope:**`.
- Labels used for such work:
  `enhancement`,
  `ready-for-agent`,
  `difficulty:easy|medium|hard`;
  `needs-triage` when a human must choose between competing actions (`doc/agent/triage-labels.md`).
- 350 open issues total;
  highest issue number seen: 610.

## Scratch tooling (`${HOME}/temp/agent/slopo-issues/`, outside the repo)

- `parse_clusters.py` → `clusters.jsonl`:
  one JSON record per cluster (number,
  score,
  hash,
  sections with shared body,
  context groups,
  unit paths and line ranges).
  Validated;
  rerun any time.
- `stats1.py`,
  `stats2.py`,
  `stats3_design.py`:
  shape statistics quoted in this handover.
- `open-issues.tsv`:
  dump of open issues (number,
  labels,
  title) for duplicate checks.
- `review/ledger.jsonl` (to be created):
  durable per-cluster verdicts.
  Append-only;
  survives compaction.
- `review/digest-<batch>.txt` (to be created):
  condensed per-cluster digests for reading.
- `append_ignore_block.py`:
  built the originally posted proposal blocks.
  Superseded on 2026-10-09 and no longer correct to rerun:
  it truncates each comment at 130 characters,
  prefixes cluster ordinals,
  and groups by concept rather than by recorded verdict.
  Its replacement lives in `${HOME}/temp/agent/review-659/work/` as `build_blocks.py` (category-grouped blocks,
  complete comments,
  dead-key mapping,
  held-back list) plus `build_bodies.py` and `specs_65[6789].py` (asserted narrative patches per issue).
  Rerun those,
  not this.

Report grammar (slopo source `slopo/result/report/markdown/analyze.py`):
each `### ______ N ______` section is one body-hash group;
path lines may be followed by a context code block;
the last code block in a section is the shared body.

## Review method (per user instruction 8)

Every one of the 1008 clusters gets an individual recorded verdict,
in theme order so related clusters are judged together:

1.  Generate a condensed digest per cluster (paths,
    line ranges,
    signature or context line,
    first ~200 characters of each distinct body).
2.  Read the digest,
    inspect the real files in the repo where the verdict depends on facts
    (generated headers,
    tracked status,
    consumers,
    package ownership).
3.  Where a mechanical invariant makes the verdict certain (for example both units are the same line
    range in two byte-identical files),
    verify the invariant programmatically per cluster and record `pattern-verified` plus the check that passed.
    Otherwise record `digest-read` or `file-inspected`.
4.  Append one ledger row per cluster:
    cluster number,
    hash,
    theme,
    verdict category,
    evidence,
    review mode,
    issue number (filled when the issue is opened).

Verdict categories:

- `DEDUPE-ARTIFACT`:
  duplicated generated or vendored artifact;
  fix the producer or layout.
- `REMOVE-MIRROR`:
  a mirrored source tree that should import from its owner.
- `EXTRACT-SHARED`:
  real duplicated logic;
  extract a shared helper,
  module,
  or crate.
- `CONSOLIDATE-CONFIG`:
  duplicated configuration or manifest content.
- `CROSS-LANGUAGE-DRIFT`:
  parallel implementations in different languages;
  remediation is a rewrite,
  not a shared function.
- `GENERATOR-SIDE`:
  duplication lives in generated corpora;
  fix the generator.
- `INTENTIONAL-VARIANT`,
  `STRUCTURAL-IDIOM`,
  `COINCIDENTAL-SHAPE`,
  `BOILERPLATE-TRIVIAL`,
  `TEST-OR-GENERATED`:
  dismissal categories matching `slopo.ignore.txt`;
  propose ignore entries.
- `UNCERTAIN`:
  competing actions are equally valid;
  the issue must name all of them.

## Theme inventory (current view, to be refined per cluster)

### Theme 1: duplicated generated `support.js` (159 clusters)

`music-player/design/support.js` and `music-player/design/candidates/support.js` are byte-identical
(md5 `951ae391b8ae72ef12e671c2fad23353`,
69150 bytes).
First line:
`GENERATED from dc-runtime/src/*.ts — do not edit. Rebuild with cd dc-runtime && bun run build`.
97 HTML files load `./support.js` relatively (96 in `candidates/`,
plus `design/Decisions.dc.html`).
Each cluster pairs one function with itself across the two copies.
The generator project `dc-runtime` does not exist anywhere under `~`;
the only `dc-runtime` references in the repo are inside the two generated copies
(17 occurrences each).
Both copies are untracked because of the blanket `*.js` ignore.

### Theme 2: vendored `_ds_bundle.js` (10 clusters)

`music-player/design/_ds/material-design-3-design-system-503c35…/_ds_bundle.js`,
3214 lines,
untracked,
referenced by no HTML,
`.mjs`,
or `support.js` (the pages use only `_ds/.../tokens/*.css`).
Clusters 261 and 272 hold 34 units each of repeated Babel `_extends` helper output.
A second `_ds` tree exists at `design/candidates/_ds/`.

### Theme 3: `git-policy/cli/src/optional/` mirror tree (106 clusters touch it, 223 touch the package)

Mirrors sibling package sources:
`repository-policy` (66 units),
`forbidden-strings` (29),
`markdown-lint` (14).
Every one of the 106 pairs an `optional/` path with a sibling `git-policy` package path.
Duplicated file pairs include `dependent-version-bump.ts`,
`dependent-version-bump-policy.ts`,
`bump-dependents-worktree.ts`,
`dependent-bump-workflow.ts`,
`materialize-candidates.ts`,
`scan-candidates.ts`,
`rewrite-candidates.ts` (9 to 13 clusters each).

### Theme 4: `.fuzz` sidecar coverage harness (125 clusters touch a `.fuzz` package)

Duplicated harness files across roughly 13 sidecars:
`coverage-report.ts` (106 units),
`coverage-driver.ts` (63),
`coverage-v8.ts` (24),
`coverage-aggregate.ts` (18),
`coverage-console.ts`,
`coverage-fixtures.ts`,
`store-adapters.ts`,
`cache-adapters.ts`,
`workload.ts`,
`surface-type-cost-family.ts`,
`mutation-differential-case.ts`.

### Theme 5: generated type-soundness corpora (deepmerge-ts.fuzz)

`type-soundness.generated.ts` (1000 units) and `declared-type-soundness.generated.ts` (439 units).
Cluster 269 alone holds 1439 units across 2 files in 1162 sections.

### Theme 6: `module/logger` transpiled `.js` beside `.ts` (58 clusters)

`src/create-logger.unit.test.js`,
`src/sink/console.js` with `console.ts`,
`src/sink/opfs.js` with `opfs.ts`,
`src/sink/record-buffer.js` with `record-buffer.ts`,
`src/sink/file.js` with `file.ts`,
and similar.
Same root cause as the blanket `*.js` ignore:
build output indexed next to its source.

### Theme 7: `file-manager` vs `file-manager-gtk-sticky` Rust twins (40 pair clusters, 52 touch either)

`strip.rs`,
`pane.rs`,
and siblings duplicated between the two desktop apps (10 clusters each for those two files).

### Theme 8: music-player Android Kotlin vs desktop Rust core (19 pair clusters)

Tracked by `package/music-player/PROPOSAL.shared-core.md`;
`slopo.ignore.txt` deliberately keeps these visible as a standing drift reminder and forbids dismissing them.

### Theme 9: `module/or-throw` (7 clusters, 125 units)

Cluster 662 holds 109 units over 26 files.
Likely per-type sibling guards;
may be intentional variants.
Needs investigation.

### Theme 10: `module/i18n-compose` (24 clusters)

Per-locale renderers.
The prior review dismissed comparable clusters as STRUCTURAL-IDIOM.

### Theme 11: `oxlint-plugin/prefer-readonly-parameter-type` (14 self clusters)

Per-rule scaffolding;
compare against prior STRUCTURAL-IDIOM dismissals.

### Theme 12: residual tail

Everything else.
Largest remaining areas by unit count:
`git-policy/repository` (66 units,
63 clusters),
`module/or-throw`,
`music-player/android-app` (48),
`cli/mvm` (37),
`cli/wg-quicker` (34),
`webapp-productivity/done` (31),
`rust-module/forbidden-regex` (30),
`git-policy/forbidden-strings`
(29),
`module/toml-edit` (26),
`agent-harness-shared/search-fetch` (26),
`dev-script/file-enforcer`
(25),
`linter/monochromatic-lint` (25),
`config/rolldown` (24),
`ssg/aquati.cat` (23),
`oxlint-plugin/stylistic` (23),
`pi-plugin/auto-mode` (22),
`pi-plugin/advisor` (21),
`claude-code-plugin/source` (21),
`desktop-app/ide` (21),
`pi-plugin/model-retirement` (19).
Also:
root `file-enforcer.config.ts` appears in 10 clusters (self-similar within one file).

## Progress log

- Session start:
  parsed and validated all 1008 clusters;
  measured shape statistics;
  investigated themes 1 and 2 in the repo (generated headers,
  tracked status,
  consumers,
  missing generator).
- Built `classify.py` (1008 of 1008 clusters themed,
  0 residual),
  `schedule.py`,
  `read_batch.py`
  (43 batches capped at 45 KiB and 1800 lines each,
  cluster 269 gets slice mode),
  `digest.py`,
  and `ledger.py` with `import`,
  `concepts`,
  `coverage`,
  `missing`,
  `set-issue` and `export` subcommands.
- Batches 1 to 20 reviewed in full text,
  plus programmatic verification of two whole themes:
  **736 of 1008 clusters** have ledger rows (`review/ledger.jsonl`).
- Themes finished:
  `tail` (349),
  `design-support-duplicate` (159),
  `fuzz-harness` (122),
  `git-policy-optional-mirror` (106:
  98 verified generated mirrors,
  8 hand-read cross-cutting).
- Themes left (272 clusters,
  17 batches from `read_remaining.py --plan`):
  `git-policy-other` 87,
  `file-manager-twins` 40,
  `logger-js-ts-pairs` 27,
  `music-player-cross-language` 24,
  `i18n-compose` 24,
  `logger-js-only` 23,
  `prefer-readonly-parameter-type` 14,
  `design-ds-bundle` 10,
  `file-manager-mixed` 8,
  `or-throw` 7,
  `logger-ts-only` 5,
  `file-manager-self` 2,
  `fuzz-generated-corpus` 1.
- Issues opened so far (cluster counts from the ledger):
  - **#611** design `support.js` duplicate artifact (159)
  - **#612** git-policy `src/optional` generated mirror (99)
  - **#613** shared fuzz coverage harness (44)
  - **#614** transpiled `.js` emitted beside `.ts` sources (71)
  - **#615** vendored `_ds_bundle.js` loaded by nothing (10)
  - **#616** vendored,
    generated,
    archived and test-only trees (11)
  - **#617** shared ASCII character-class and text-scan module (16)
  - **#618** shared record and value type-guard family (6)
  - **#619** `module/fs-path` error-code guards,
    fs probes and path relations (13)
  - **#620** shared disposables for temp dirs and process globals (5)
  - **#621** shared fake Pi extension host and verify runner (14)
  - **#622** file-manager GTK shell versus sticky prototype (40)
  - **#623** music-player shared Rust core (22)
  - **#624** pi-plugin shared config,
    model-selection and message helpers (14)
  - **#625** spawn state and launch flow shared with `claude-code-plugin` (7)
  - **#626** git-policy trust registry admission logic (16)
  - **#627** git-policy patch,
    ordering,
    path-safety and git-invocation helpers (17)
  - **#628** git-policy lock candidate directory permissions (5)
  - **#629** git-policy fixture support modules (12)
  - **#630** git-policy e2e scenario fixtures (15)
  - **#631** git-policy Node engine version contract (4)
  - **#632** git-policy perf measurement and statistics (6)
  - **#633** root `file-enforcer.config.ts` re-implementing package helpers (5)
  - **#634** `monochromatic-lint` consuming `rust-linter-core`,
    plus the `end_line` defect (11)
  - **#635** `linter/rust` CLI versus LSP sharing (3)
  - **#636** `search-fetch` JSON HTTP transport (6)
  - **#637** Electron main-process lifecycle in `electron-infra` (10)
  - **#638** Android music-player intra-app duplication (5)
- Issue creation is scripted:
  write the narrative to `issues/NN-<slug>.md`,
  add an entry to `specs/batch-<x>.json` (id,
  narrative,
  concepts,
  title,
  labels) and run `python3 create_issues.py specs/batch-<x>.json`.
  It builds the body with the compact cluster list,
  creates the issue with `gh`,
  appends to `review/created-issues.json` (so a rerun skips it) and tags the ledger rows.
  It prints an em-dash count per body as a `WR2` check;
  every body so far reports 0.

### Verification scripts and their controls

- `verify_support.py` checks,
  per cluster,
  that every unit is in the two `support.js` copies,
  that the reported range exists in both,
  that the two slices are equal,
  and that the reported body's token sequence is a subsequence of the slice (slopo strips comments,
  so a literal substring test is wrong).
  Result:
  159 of 159 clusters pass,
  0 hard failures.
  Eleven clusters raised anchor warnings because the
  reported range is wider than the body (nested blocks and arrow bodies);
  all eleven were then read by hand and recorded as `pattern-verified+hand-read`.
- `control_support.py` is the positive control for that check:
  17 non-theme clusters fail as expected,
  a body swapped from another cluster fails,
  the same range moved 400 lines fails,
  and the unmodified cluster passes.
- `analyze_mirror.py` classifies the `git-policy-optional-mirror` theme:
  98 clusters are pure canonical-versus-mirror pairs,
  8 also carry unrelated units and were read by hand (2,
  4,
  5,
  23,
  95,
  102,
  108,
  139).
- `verify_mirror.py` regenerates all 18 mirrored files from their canonical sources using the exact
  transformations declared in root `file-enforcer.config.ts` (Generated-from header,
  `git-policy-api/ts` to `../../api/index.ts`,
  and for repository-policy also `git-policy-markdown-lint/ts` to
  `../markdown-lint/index.ts`) and compares byte for byte:
  **18 of 18 match,
  0 mismatches**.
  That is the evidence behind the GENERATED-MIRROR verdicts.
- `read_remaining.py` builds a batch plan over only the clusters that still lack a ledger row,
  in theme order,
  with the same 45 KiB and 1800 line caps.

### Structural finding: untracked build output is indexed

Measured with `stats4_js.py`:
248 clusters contain a `.js` unit.

- 30 clusters are `.js`-only where every `.js` has a `.ts` sibling on disk.
- 49 clusters mix `.js` and `.ts` units,
  typically one source file paired with its own output.
- 169 clusters are `.js` with no `.ts` sibling,
  and they are exactly theme 1 (159,
  the two generated `support.js` copies) and theme 2 (10,
  the vendored `_ds_bundle.js`).

Producer evidence:
`package/module/logger/src/create-logger.unit.test.js` begins with TypeScript's
`__addDisposableResource` downlevel helper,
which identifies tsc-style emit landing beside sources.
`lint:types` runs `tsc --build` through `package/dev-script/task-util`'s tsc-filter,
while `package/config/typescript/tsconfig.options.json:43,80` declares `outDir: dist/final/types` and `noEmit: true`.
The emitted `.js` files are untracked because `.gitignore:57` ignores `*.js`,
so nothing in the repo notices them.
Action for the issue:
find the emitting task and make it emit into the already-excluded `dist` tree or stop emitting;
do not propose a new exclusion pattern.

### Structural finding: the git-policy `src/optional` tree is generated

Root `file-enforcer.config.ts` generates `package/git-policy/cli/src/optional/**` from canonical
package sources through three mirror closures (`mirrorRepositoryPolicy` at 2284-2299,
`mirrorForbiddenStringsPolicy` at 2308-2319,
`mirrorMarkdownLintPolicy` at 2326-2337),
rewriting `@monochromatic-dev/git-policy-api/ts` and `@monochromatic-dev/git-policy-markdown-lint/ts` imports to
relative paths and prepending a `Generated from ... by file-enforcer; edit canonical source owner.` header.
Verified:
18 files are mirrored (8 repository-policy,
6 forbidden-strings,
4 markdown-lint) and 18 files in that tree carry the header.
`package/git-policy/cli/package.json` lists only
`@monochromatic-dev/git-policy-repository` as a workspace devDependency,
so the mirror is how `src/authoring.ts` reaches the api,
markdown-lint and forbidden-strings policies.
`doc/decision/npm-publishing.md:81-86` records that the `./ts` subpath is stripped at publish and the
published surface is the bundled artifact,
so the mirror is not needed for published-source self-containment.

Consequence for theme 3:
its 106 clusters pair a canonical source with its generated mirror,
the same shape as the transpiled `.js` pairs.
Per-hash dismissal is unstable for them,
because editing a canonical file changes both bodies and therefore the cluster hash.
The issue must present the competing actions:
keep the mirror and accept the churn,
delete it and add the three packages as workspace devDependencies so rolldown bundles them,
or emit the copies into an already-excluded build directory.

Generated-artifact clusters found so far,
roughly a third of the report:
30 `.js`-only clusters plus the `.js` units of 49 mixed clusters (transpiled output),
159 (theme 1 generated `support.js`),
106 (theme 3 generated mirror) and 10 (theme 2 vendored bundle).

### Re-surfaced prior dismissals found so far

These clusters match an entry already recorded in `slopo.ignore.txt`,
whose hash no longer matches:

- `0f21701dfcb4` bitset empty-check:
  cluster 586.
- `f498089d4a03`,
  `e3a81ba95d1e`,
  `13ad287ede50` sheng/sheng2 SIMD kernels:
  cluster 604, 771.
- `1fa31c0bbf53` per-event touch handlers:
  cluster 617.
- `fce6f6ca1d38` one-line send_and_wake wrapper:
  cluster 636.
- `9052405ce43f` atomic-store setter across audio backends:
  cluster 669.
- `714056a4f14c` mirror keydown/keyup handlers:
  clusters 728, 804.
- `a1b664fb91ed` sync/async captureError twins:
  cluster 730.
- `fedafcaaa399` lazyOnce/lazyOnceAsync twins:
  cluster 753.
- `54a947960da7` isPrefix/isStrictPrefix:
  cluster 764.
- `676b3bc00e50` sync/async queryBackend twins:
  cluster 810.
- `0a3773a1c347` error-subclass constructors:
  clusters 298,
  311,
  317, 346.
- `a907be03b808` web-component constructor boilerplate:
  cluster 305.
- `8df402384c84` truepeak bench harness closures:
  clusters 643, 707.
- `1682a0e0531e` morph-compact onEnd fragment:
  cluster 601,
  now part of a wider transport finding.
- `b9640ab1d320` browserslist import wrappers:
  cluster 439.
- `da53cb2e3bfa`,
  `6ddb97d5cd76` transpiled handover output:
  clusters 654, 661.
- `4e3502a0862f` sync/async readCssFile twins:
  cluster 910.
- `77653aa954c8` per-transport onTimeout handlers:
  cluster 928,
  now folded into the morph-compact transport finding.
- `0a3773a1c347` error-subclass constructors:
  clusters 947 as well.

They belong to one issue proposing refreshed ignore hashes,
kept separate from the code-change issues.

### Other facts learned in batches 6 to 10

- Twelve `pi-plugin/*/src/mise.verify-extension.ts` files exist,
  plus five more harness files
  (`pi-test-harness.ts`,
  `test-support.ts`,
  `test-fixtures.ts`),
  so the fake host and the verify-built-extension runner are each maintained about twelve times (clusters 244,
  369,
  576,
  572).
- `rust-module/rust-linter-core/src/diagnostic.rs` has a latent correctness defect:
  `end_line()` returns the start line because `Span` carries only offset,
  length,
  line and column,
  and `end_column()` adds a byte length to a column.
  Neither accessor has a caller (cluster 631).
- `dev-script/vm-builder/src/build-and-import.ts` and `src/import.ts` duplicate at least five whole
  functions and have already drifted:
  `copyToLibvirtImages` chowns to `process.env.USER ?? 'user'`
  in one and to a `CURRENT_USER` constant in the other (clusters 642,
  649,
  690,
  699,
  736).
- `pi-plugin/auto-mode` maintains two parallel trusted-temp-path modules that duplicate
  `realpathOrUnavailable` three times and the trusted-dir containment test twice (clusters 697,
  802).
- `module/toml-edit`'s `build-comments.ts` and `comments.ts` duplicate the trailing-comment scan
  (clusters 714,
  783),
  and `agent-harness-shared/search-fetch`'s `client-http.ts` and `exa-http.ts`
  duplicate abort classification and JSON parse errors (clusters 676,
  812).
  Both pairs are already catalogued as substantive in `doc/troubleshooting/slopo-threshold-tuning.md`.
- Open issue #47 already claims the duplicated webapp helpers (`jsonResponse`,
  `isRecord`,
  `resolvePort`,
  and four more) but targets `packages/module/es` and carries `blocked-on-185-r2`,
  so new evidence goes there as a comment instead of a competing issue (cluster 683).

### Facts learned while reviewing batches 1 to 5

- `module/es` is slated for deletion (issue #185,
  and #50 carries `blocked-on-185-r2`),
  so no issue may propose it as the home for an extracted helper.
  Existing focused homes seen so far:
  `module/fs-path`,
  `module/caught-value`,
  `module/numeric-format`,
  `module/hyperscript`,
  `module/or-throw`,
  `module/test-expect`,
  `module/throws`,
  `module/test-diagnostic`,
  `agent-harness-shared/text-scan`,
  `agent-harness-shared/truncate`,
  `oxlint-plugin/shared`,
  `pi-shared/model-selection`,
  `package/test-fixture`,
  `package/rust-module/*`.
- `rust-linter-plugin/builtin/Cargo.toml` depends on `monochromatic-rust-linter-core` and
  `monochromatic-rust-linter-pattern`;
  `linter/monochromatic-lint/Cargo.toml` depends on `monochromatic-jsonc-edit` but not on `rust-linter-core`,
  which is why it re-implements line starts,
  spans and rule helpers (clusters 147,
  170,
  259,
  265,
  282,
  296).
- `pi-plugin/spawn` already decomposes the spawn flow into `initialSpawnState`,
  `writeInitialSpawnState`,
  `terminalInvocation` and `launchDetachedTerminal`,
  while `claude-code-plugin/source/src/handler/claude-spawn` inlines the same flow (clusters 146,
  191,
  200,
  288,
  290,
  326,
  338).
  The pi side is the more testable copy,
  so it is the merge target.
- The fake Pi extension host is copied per plugin in `pi-plugin/*/src/mise.verify-extension.ts`,
  `pi-test-harness.ts`,
  `test-support.ts` and `test-fixtures.ts` (clusters 192,
  194,
  201,
  205,
  208,
  213,
  223,
  244,
  283, 345) and drifts in which API members it fakes.
- Root `file-enforcer.config.ts` re-implements helpers that its own package or siblings own
  (clusters 151,
  226,
  309,
  344);
  `AD1` permits root configs to import workspace packages,
  and `WC2` requires checking `file-enforcer.config.ts` management before editing it.
- `module/numeric-format` already owns `formatDuration` and `formatBytes`,
  which other packages re-derive (clusters 260,
  286).
  One cluster (260) also indexes the transpiled `.js` sibling of a `.ts` source,
  confirming that blanket `*.js` gitignore does not keep build output out of slopo.

### Concept keys accumulated so far (issue candidates)

`json-manifest-serialize`,
`html-xml-escape`,
`node-error-code-guard`,
`ascii-digit-string-predicate`,
`ascii-digit-char-predicate`,
`ascii-whitespace-char-predicate`,
`whitespace-tokenizer`,
`whitespace-cursor-scan`,
`digit-cursor-scan`,
`read-text-if-exists-sentinel`,
`fs-absent-sentinel-helpers`,
`path-ancestor-relation`,
`rust-lexical-path-normalize`,
`config-file-module-mirror`,
`root-config-reimplements-package-helper`,
`root-config-internal-duplication`,
`strip-trailing-line-break`,
`numeric-clamp`,
`string-array-guard`,
`string-type-guards`,
`numeric-range-guard`,
`cloudflare-worker-shared-scaffolding`,
`lfs-oid-validation`,
`glob-meta-index`,
`glob-split-helper`,
`tsdoc-block-predicate`,
`sum-numbers`,
`spawn-plugin-parallel-port`,
`pi-extension-host-fake-harness`,
`message-content-text`,
`model-shape-guard`,
`model-selection-reuse`,
`pi-config-scope-paths`,
`project-context-file-isolation`,
`rust-linter-source-span`,
`monochromatic-lint-rust-rules`,
`duration-format-reuse`,
`byte-size-format`,
`xdg-cache-dir-resolution`,
`jsonl-line-parse`,
`lsp-header-framing`,
`slint-backend-install`,
`mvm-vmsync-parallel-config`,
`mvm-transfer-command`,
`node-runtime-detection`,
`git-worktree-list-parsing`,
`markdown-inline-escape`,
`git-policy-e2e-attempt-reporting`,
`forbidden-regex-codec-helpers`,
`abort-controller-disposable`,
`child-process-capture`,
`signal-shutdown-cleanup`,
`inline-assertion-helpers`,
`css-token-renderers`,
`css-font-face-renderers`,
`offset-parse-error`,
`line-ending-normalization`,
plus dismissal concepts `error-subclass-constructor`,
`rust-display-one-line`,
`rust-error-constructor-one-line`,
`web-component-constructor`,
`null-prototype-record`,
`fork-error-classes`,
`fork-test-support-scaffolding`,
`harness-stderr-fail`,
`rust-cursor-eof`,
`rust-parse-error-display`,
`rust-severity-name`,
`module-id-query-strip`,
`search-ui-wiring`,
`multi-key-comparator`,
`key-allowlist-filter`.

## Final state

The task is complete.
All 1008 clusters were reviewed individually and each one is covered by a GitHub issue.

- Review:
  1008 of 1008 ledger rows,
  0 missing (`python3 ledger.py coverage`).
- Issues:
  **50**,
  numbered #611 through #660,
  covering 1008 clusters with no overlap and no gap
  (the per-issue counts sum to 1008;
  `review/created-issues.json` and the ledger agree).
- Grouping:
  `issue-groups.json` holds 47 groups;
  `validate_groups.py` confirms every concept appears in exactly one group and every cluster maps to one issue.

Issue map,
ordered by cluster count,
generated from the ledger and the live issue titles:

- #611 refactor(music-player-design):
  emit one support.js instead of two byte-identical copies (159 duplicate
- clusters):
  159 clusters
- #612 refactor(git-policy-cli):
  decide the fate of the generated src/optional mirror tree (99 duplicate clusters):
  99
- clusters
- #614 build(*):
  transpiled .js is emitted beside .ts sources in src/,
  producing 71 duplicate clusters:
  71 clusters
- #657 chore(slopo):
  dismiss 50 intentional-variant duplicate clusters and refresh 17 superseded ignore hashes:
  50
- clusters (retitled 2026-10-09 to
- `chore(slopo): dismiss 47 variant clusters, hold 3 uncertain ones visible, and replace 15 dead ignore keys`)
- #658 chore(slopo):
  dismiss 45 structural-idiom duplicate clusters (per-locale grammars,
  coverage probes,
  per-kind
- branches):
  45 clusters (retitled 2026-10-09 to
- `chore(slopo): dismiss 45 clusters (44 structural-idiom, 1 intentional-variant) and replace 2 dead ignore keys`)
- #613 refactor(*):
  extract one shared fuzz coverage harness from 13 sidecar copies (44 duplicate clusters):
  44 clusters
- #622 refactor(file-manager):
  share the GTK shell with the sticky prototype or settle its fate (40 clusters,
  6
- behaviour drifts):
  40 clusters
- #656 chore(slopo):
  dismiss 33 boilerplate-trivial duplicate clusters and refresh 8 superseded ignore hashes:
  33
- clusters (retitled 2026-10-09 to
- `chore(slopo): dismiss 33 clusters (32 boilerplate-trivial, 1 test-or-generated) and replace 6 dead ignore keys`)
- #646 refactor(*):
  internal duplication inside the fuzz sidecars,
  including two names for one enumerability test (26
- clusters):
  29 clusters
- #623 refactor(music-player):
  extract the duplicated Rust decode,
  opus and truepeak core into a shared crate (22
- clusters):
  22 clusters
- #659 chore(slopo):
  dismiss 22 coincidental-shape duplicate clusters:
  22 clusters (retitled 2026-10-09 to
- `chore(slopo): dismiss 22 clusters (20 coincidental-shape, 1 structural-idiom, 1 boilerplate-trivial)`)
- #644 refactor(dev-script):
  shared steps in vm-builder,
  watch-restart,
  file-enforcer,
  deps-cube and tofu (20
- clusters):
  20 clusters
- #627 refactor(git-policy-cli):
  shared patch,
  ordering,
  path-safety,
  liveness and git-invocation helpers (17 clusters,
- 4 defects):
  17 clusters
- #647 refactor(rust-module-forbidden-regex):
  share the bench port helpers,
  codec mappings and bench harness (17
- clusters):
  17 clusters
- #617 refactor(*):
  one shared ASCII character-class and text-scan module (16 clusters,
  70 call sites):
  16 clusters
- #626 refactor(git-policy-cli):
  one copy of the trust registry admission logic and one explicit-trust flow (16
- clusters):
  16 clusters
- #630 refactor(git-policy-cli):
  decide how much of the e2e scenario fixtures should be shared (15 clusters):
  15
- clusters
- #621 refactor(pi-plugin):
  one shared fake Pi extension host and verify-built-extension runner (14 clusters,
  12
- packages):
  14 clusters
- #624 refactor(pi-plugin):
  import the pi host config,
  model-selection and message helpers instead of re-deriving them
- (14 clusters):
  14 clusters
- #619 refactor(module-fs-path):
  consolidate error-code guards,
  fs probes and path relations;
  four probes are wrong
- today (14 clusters):
  13 clusters
- #629 refactor(git-policy-cli):
  one fixture support module per language for the trust,
  e2e and perf fixtures (12
- clusters):
  12 clusters
- #640 fix(oxlint-plugin-prefer-readonly-parameter-type):
  three copied analysis helpers have diverged and can report
- differently (12 clusters):
  12 clusters
- #616 chore(slopo):
  recognise vendored,
  generated,
  archived and test-only trees in the duplicate-code review (11
- clusters):
  11 clusters
- #634 fix(monochromatic-lint):
  consume rust-linter-core instead of re-implementing spans and rules;
  end_line() returns
- the start line (10 clusters):
  11 clusters
- #639 refactor(i18n-compose):
  move the locale-independent render helpers out of the per-locale trees (11 clusters):
  11
- clusters
- #643 refactor(wg-quicker):
  shared runtime paths,
  JSON parsing and Rust helpers;
  two duplications are already wrong
- (11 clusters):
  11 clusters
- #649 refactor(ssg-aquati-cat):
  share the question components,
  page shell,
  colour tokens and CSS base styles (9
- clusters):
  11 clusters
- #652 refactor(*):
  shared domain helpers for LFS oids,
  JSONL,
  git worktrees and cache directories (9 clusters):
  11
- clusters
- #653 refactor(module-logger):
  share the buffered-sink batching,
  the conf watcher close and the morph-compact IPC
- transport (11 clusters):
  11 clusters
- #615 refactor(music-player-design):
  the vendored _ds_bundle.js is loaded by nothing (10 duplicate clusters):
  10
- clusters
- #637 refactor(electron-infra):
  share the Electron main-process lifecycle and staging between the two Electron apps
- (10 clusters):
  10 clusters
- #642 refactor(module-toml-edit):
  consolidate the comment scans,
  block matchers and trivia scanners (9 clusters):
  10
- clusters
- #648 refactor(webapp-productivity):
  shared api-action,
  payload and projection helpers in done,
  doodle-widget and rss
- (8 clusters):
  10 clusters
- #650 refactor(*):
  shared text,
  escape and number formatting helpers;
  two copies are already wrong (10 clusters):
  10
- clusters
- #641 refactor(oxlint-plugin):
  move the duplicated rule helpers into the shared plugin modules (9 clusters):
  9 clusters
- #645 refactor(mvm):
  shared name validation,
  backend command skeleton and transfer helpers across mvm,
  vmsync and the
- MCP server (9 clusters):
  9 clusters
- #655 refactor(pi-plugin-auto-mode):
  merge the two parallel trusted-temp-path modules that decide a write boundary (9
- clusters):
  9 clusters
- #654 refactor(desktop-app):
  share the Slint backend install,
  Wayland helpers and IDE crate internals (8 clusters):
  8
- clusters
- #625 refactor(claude-code-plugin):
  share the spawn state and launch flow with pi-plugin/spawn;
  two silent catches (7
- clusters):
  7 clusters
- #651 refactor(*):
  shared subprocess,
  worker,
  PATH-lookup and shutdown helpers (7 clusters):
  7 clusters
- #660 refactor(*):
  seven duplications where consolidate-or-dismiss is a judgement call (7 clusters):
  7 clusters
- #618 refactor(*):
  one shared record and value type-guard family;
  two isRecord copies accept arrays (6 clusters,
  90
- sites):
  6 clusters
- #632 refactor(git-policy-cli):
  shared paired-measurement and statistics helpers for the latency benchmarks (6
- clusters):
  6 clusters
- #636 refactor(search-fetch):
  one JSON HTTP transport for the Linkup and Exa clients (6 clusters):
  6 clusters
- #620 refactor(*):
  shared disposables for temp directories and process-global overrides;
  two restores are wrong (5
- clusters,
  45 sites):
  5 clusters
- #628 fix(git-policy-cli):
  one lock candidate directory can be created without its private mode (5 clusters):
  5
- clusters
- #633 refactor(file-enforcer):
  root file-enforcer.config.ts re-implements helpers its own packages own (5 clusters):
  5
- clusters
- #638 refactor(music-player-android):
  intra-Android duplication in the player controller,
  service and Compose UI (5
- clusters):
  5 clusters
- #631 refactor(git-policy-cli):
  one module for the Node engine version contract shared by the build config and host
- evidence (4 clusters):
  4 clusters
- #635 refactor(linter-rust):
  share the rule loop,
  LSP framing and document sync between the CLI and the language
- server (3 clusters):
  3 clusters

Defects found while reviewing,
filed inside the issue that owns the surrounding duplication:

- `rust-linter-core`'s `Diagnostic::end_line()` returns the start line and `end_column()` adds a byte
  length to a column;
  neither has a caller (#634).
- `owner-lock`'s candidate directory is created without the `chmod` that defeats the umask,
  while the journal lock's is (#628).
- Three filesystem probes report any error as "absent",
  and one discards its caught value (#619).
- `git-policy`'s byte-order comparators disagree between `latin1` and `utf8` (#627).
- The traversal-segment predicate in the patch path accepts an empty segment (#627).
- Process liveness treats `EPERM` as alive in one module and throws in another (#627).
- Two `isRecord` families accept arrays under a name that says record (#618).
- `prefer-readonly-parameter-type`'s provenance analysis misses shorthand properties that its reach analysis handles,
  and two array-index classifiers disagree (#640).
- `pi-plugin/search-fetch`'s verification task leaks a throwaway `HOME`,
  and three plugins record provider registrations three different ways (#621).
- `auto-mode`'s model ranking lacks the shared comparator's version tiebreak,
  and one failure has two different remediation messages (#624).
- `claude-code-plugin`'s spawn state updates swallow every error (#625).
- `vm-builder`'s two entry points chown an imported image to different owners (#644).
- `wg-quicker`'s desired and installed route identities compute the same key,
  and one JSON parser drops its cause (#643).
- The i18n Catalan renderer inherited the English `+ "s"` plural fallback (#639);
  it no longer does.
- The music-player Android and desktop `PlayerError` enums have diverged in length (#623).

## Next action

None required for this task.
Follow-ups a maintainer may want:

1.  Answer the decision questions the issues ask.
    The 2026-10-20 backlog triage
    (`doc/handover/issue-triage-2026-10-20.md`) routed all nine:
    #611,
    #616,
    #622,
    #623 and #660 are `ready-for-human` with their competing actions restated in the triage comments,
    #613,
    #614 and #630 are `ready-for-agent` on the standing default their acceptance criteria pin,
    and #612 was closed not planned on 2026-10-19 (its mirror code left the tree with the retired TypeScript wrapper in
    `642b6d72cb`).
2.  The four dismissal issues (#656,
    #657,
    #658,
    #659) are settled:
    the maintainer's 2026-10-09 accepted
    batches were applied to `slopo.ignore.txt` in commit `02cacf2ba4` (the file header records the 67
    accepted entries and the report count dropped from 1008 clusters to 941),
    and the 2026-10-20 triage closed all four as `wontfix` with that evidence.
    The held patterns live in #664 to #673.
    The dead-key cleanup they depend on is recorded in `doc/troubleshooting/slopo-threshold-tuning.md` under
    "Open cleanup decision for the 55 dead keys".
3.  If the report is regenerated,
    re-run the review scripts.
    They are deterministic and validate themselves:
    `parse_clusters.py` checks every cluster against `index.md`,
    `control_support.py` proves the duplicate-artifact check can fail,
    and `verify_mirror.py` proves the mirror relationship byte-for-byte.
4.  Read `doc/planning/slopo-dismissed-cluster-actionability.md` before accepting any dismissal batch.
    It measures what this review never did:
    the size of the family behind each pair.
    The error-class constructor idiom alone spans 212 indexed units across 147 files,
    all above the hand-tuned `body_node_count_threshold: 13`,
    and this review saw it only as 17 clusters split across four issues and four verdicts,
    12 of them dismissed as trivial.
    The unit of judgement here was the cluster;
    duplication lives in families,
    and similarity clustering cannot size one.

## Corrections applied on 2026-10-09

A framing review of #659 (`doc/planning/issue-659-coincidental-shape-framing.md`) found defects the generator shared
with all four dismissal issues.
The bodies of #656,
#657,
#658 and #659 were corrected in place,
each with a comment recording what changed and the measurement behind it.
Nothing was written to `slopo.ignore.txt`;
the accept decision is still the maintainer's.

Generator defects,
all confirmed by measurement:

- `append_ignore_block.py` truncated each comment at 130 characters and appended ` ...`,
  so every proposed entry lost the half of its rationale that names the second side.
- It prefixed each comment with a cluster ordinal.
  Ordinals come from `enumerate(clusters, 1)` at report time
  (`slopo/result/report/markdown/analyze.py:22-23`),
  so they denote a different cluster after the next regeneration.
- It grouped entries by concept and assigned concepts to issues wholesale,
  which put clusters under a heading their own ledger verdict contradicts:
  9 of the 150 clusters across the four issues.
  #656 carried C284
  (`TEST-OR-GENERATED`),
  #657 carried C562,
  C622 and C721 (`UNCERTAIN`) plus C825 and C932 (`STRUCTURAL-IDIOM`),
  #658 carried C748 (`INTENTIONAL-VARIANT`),
  and #659 carried C866 (`STRUCTURAL-IDIOM`) and C989
  (`BOILERPLATE-TRIVIAL`).
  Blocks are now grouped by recorded verdict.
- One comment (C919 in #656) quoted a literal triple backtick,
  which closed the issue's fenced block early and broke the rendering of everything after it.

Content defects corrected:

- #659 described C293 in prose while proposing 22 hashes;
  C293 is `BOILERPLATE-TRIVIAL` and #656 owns it.
- #656 listed C866 and C989 among its one-line wrappers while #659 proposed their hashes.
- Superseded-key counts were unevidenced:
  #656 said eight and named six,
  #657 said seventeen and named none,
  #658 said eleven of which two are evidenced.
  The evidenced counts are 6,
  15 and 2,
  derived from ledger rows that name an existing key.
- #657's caveat named C1003 as uncertain;
  C1003 is `full-read+file-inspected` against the `p-map-fork` README.
  The three `UNCERTAIN` clusters are C562,
  C622 and C721,
  and they are now held back from the proposal rather than dismissed,
  which is why #657 proposes 47 entries.
- #647 points at "the remaining-uncertain issue" for the single-versus-batch `for_each_candidate` closure,
  but #660 covers clusters 218,
  291,
  294,
  352,
  600,
  656 and 912 and not C562.
  A comment on #647 records the dangling pointer
  and the two clusters in the same position (C622,
  C721).
- Acceptance criteria now verify by hash-set diff instead of the aggregate `Ignored N` log line,
  and heading counts are computed across all four issues together so two issues adding to one heading cannot race.

Measurements that changed the picture:

- All 55 keys in `slopo.ignore.txt` are dead against the 2026-10-07 report.
  Two probes on copies of that index,
  one with an empty ignore file and one with the real file,
  both reported `1008 clusters with 4377 units`,
  and the second printed no `Ignored` line,
  which slopo emits only when a key matches.
  The report on disk is therefore not ignore-filtered,
  and the intersection of 0 recorded in "Facts measured" means the keys are dead rather than hidden.
- Re-running `slopo analyze` on a copy of the index on 2026-10-09 reproduced the identical 1008-hash set,
  so the report is deterministic from that index and every proposed hash was live on that date.
- Churn exposure is narrower than a file-level reading suggests:
  0 of the 22 clusters in #659 share a code unit with a cluster owned by another issue,
  and no sibling issue names any of their symbols.
  The two exposed entries are C358
  and C342,
  which have units in the fuzz sidecar tree that #613 proposes to consolidate.
- slopo has no dead-key detection:
  `load_ignored` returns a set and the filter logs only an aggregate count,
  so keys
  that stop matching stay in the file silently.

### Second correction round, same day: the partition is by propagation

The first round's remaining defect was its test.
It accepted entries whose two sides differ,
then entries whose shared run is small,
then entries whose family is small.
All three are magnitude tests,
and duplication is generative:
a pattern instantiated twice is a template for the third copy.
The error-name constructor idiom was 2 sites when first written and is 210 today across 146 files,
`attachShadow(` is 22,
`.localeCompare(` is 40 and `Object.create(null` is 21.

Every one of the 86 concepts behind the 147 entries was therefore classified by whether future work will instantiate
the pattern again:
40 clusters need an owner,
40 are instances of the two-sided habit and need one policy decision,
and 67 are closed or are data.
The four issues were rebuilt around that partition and now propose 67 entries and hold 80,
each held entry naming the owner or decision it waits on.

What the second round produced:

- `doc/planning/slopo-dismissed-cluster-actionability.md`:
  the classification,
  the measurements,
  the three withdrawn tests and the instruments that replaced them.
- `doc/planning/propagating-pattern-owners.md`:
  eight drafted designs with code shape,
  migration,
  risk and falsifier,
  plus two proposed `AGENTS.md` rules with tag codes checked against both forbidden-strings appendixes.
- #665:
  the eight owner proposals as one issue.
- #664:
  the two quick-lru clusters held back as `UNCERTAIN`,
  with the review's own evidence corrected by reading the source.
  The coverage driver's eviction text is not differently formatted,
  because `renderPair` returns the same `${key}=${value}`;
  the finding is that the driver discards its array with `void evicted;` and nothing reads it.
- C562 became item 8 of #660,
  which resolves the pointer #647 made to "the remaining-uncertain issue".
- Measured site lists went to #639,
  #650,
  #617,
  #620,
  #619 and #633 for patterns they own and did not know about.
- Rule 9 of the recording convention,
  in `doc/troubleshooting/slopo-threshold-tuning.md`,
  now requires a dismissal to name the pattern's owner,
  state that it is closed,
  or state the policy that accepts the copies.
- The review ledger became a repository artifact at `doc/artifact/slopo-cluster-review-ledger-2026-10-07.jsonl`.
- `slopo.ignore.txt` was restructured into three explicit states,
  since all 55 of its keys were dead.

Lesson for the next review of this kind:
the question to ask of a duplicate pair is not how much code it shares or how many copies exist,
but who owns the pattern and what stops the next copy.

### Decisions applied the same day

The maintainer reviewed the partition and the drafted designs and decided all of it in one pass.

- The 67 bucket C entries are in `slopo.ignore.txt`,
  each under the heading its recorded verdict names.
  Verified with slopo itself against a copy of the 2026-10-07 index,
  so the reference report survived:
  the run logged `Ignored 67 previously reviewed clusters.`,
  reported 941 clusters instead of 1008,
  and the removed hash set equalled the accepted set exactly with no additions.
  Twelve dead keys whose successors were accepted were removed,
  eleven whose successors are held were kept and annotated,
  and the 23 stale keys stay commented out.
- The eight owner designs became eight issues rather than one bundled proposal:
  #666 base error class,
  #667 Rust display and constructor macros,
  #668 `io::ErrorKind` helper,
  #669 shadow-element factory,
  #670 `nullRecord()`,
  #671 `compareBy`,
  #672 module-id query stripper,
  #673 batch dispatch macro.
  #665 is their index with the sequencing.
- The two rules were redirected out of `AGENTS.md` into `.agents/skills/project-code-review/SKILL.md` as `GRW` and
  `TWS`,
  on the grounds that both were too narrow for `AGENTS.md` and apply to every development task rather than only
  to duplicate-code dismissals.
  The narrower dismissal-side form also landed as rule 9 of the recording convention in
  `doc/troubleshooting/slopo-threshold-tuning.md`.
- #664's two clusters and #660's item 8 have recorded decisions,
  both consolidating rather than dismissing.
- `slopo.conf.yaml` now says that 13 is a hand-tuned floor and that `0.8.0` defaults to 20,
  so the value is more permissive than upstream rather than less.
  `mise.toml` pins `pipx:slopo` to `0.8.0` with the reason.
  That pin is applied in the working tree but was left uncommitted,
  because the file carries an unrelated uncommitted `_.path` change that is not this work's to commit.
- No production source changed.
  Implementation belongs to #666 through #673.

## Constraints to respect

- `AUT`/`VRB`:
  the request authorizes opening issues,
  not editing repo source or `slopo.ignore.txt`.
  Dismissal findings become issue proposals,
  never direct ignore-file edits.
- Instruction 9:
  no `AGENTS.md` edits.
- `XCM`:
  no work-inviting offers in issue bodies.
- `WR2`:
  no em-dashes or en-dashes in prose written to the repo,
  this handover included.
- `MD5`:
  no pipe tables in repo docs;
  use headings and lists.
- Git commands must run from the repo root (`git -C ~/Monochromatic …`);
  the repo's `cli-git` policy rejects git invocations from subdirectories.
- `gh issue create` needs a heredoc body;
  run it from the repo root so `gh` infers `Aquaticat/Monochromatic`.
