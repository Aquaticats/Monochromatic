# Open issues outside the 2026-10-31 review, part 02 of 12, read against the tree on 2026-12-15

This file records the triage reading of 95 open issues that the whole-repository review of 2026-10-31 did not file,
part 02 of 12,
each read with `gh issue view`,
against `origin/main` at commit `0260386ef8`.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.
The run changed nothing in the repository and posted nothing to GitHub.
Each entry answers whether the issue still holds,
whether a real run met the state it describes or it is a reader's observation or a plan,
what is lost while it stays,
whether one of the three later changes overtook it,
and whether another issue of this list says the same thing.
The entries cite present files and lines on `origin/main`.
The three later changes are the split of the Git wrapper's crate,
the checkout's move to ZFS on 2026-12-13,
and `chromapm` replacing `mpm-shadow`.

## Counts

Status counts:

- Holds: 71.
- No longer holds:
  22 (165,
  171,
  192,
  193,
  203,
  206,
  211,
  212,
  218,
  239,
  264,
  272,
  281,
  282,
  292,
  293,
  294,
  295,
  299,
  300,
  305,
  309).
- Cannot tell:
  2 (199,
  259).

Evidence counts:

- A real run met the state by the issue's own evidence:
  13 (204,
  250,
  281,
  286,
  292,
  293,
  294,
  295,
  296,
  306,
  311,
  313,
  316).
- Reader's observation or plan: 80.
- Cannot tell:
  2 (199,
  259).

Later-change counts:

- Overtaken by `chromapm` replacing `mpm-shadow`:
  2 (299,
  300).
- Overtaken by the split of the Git wrapper's crate: 0.
- Overtaken by the checkout's move to ZFS on 2026-12-13: 0.
- Overtaken by none of the three: 93.

Duplicate counts:

- Another issue of this list saying the same thing: 0.
- Related issues of this list,
  named in the entries but not the same thing:
  several pairs and clusters as noted.

## Entries

### 165 TOML editor package

Status:
no longer holds.
The package is committed as `@monochromatic-dev/toml-edit-core` in `package/toml-edit/core/package.json`,
with `toml-eslint-parser` in its dependencies,
README and tests,
and active callers such as `package/dependency-catalog/cli-tighten/package.json`;
root `AUDIT.md` no longer exists,
and dependency audit notes live under `doc/audit/`.
Evidence:
reader's observation of the present tree.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 167 Forbidden-strings rule for redirection order

Status:
holds.
No forbidden-strings rule catches `2>&1 > file`,
`doc/troubleshooting/bash.md` still documents the trap,
and AGENTS.md does not point at it.
Evidence:
reader's observation.
Loss:
a contributor can commit the wrong redirection;
nothing a user meets.
Later change:
none of the three.
Other issue:
not the same as 200,
which asks for a different pattern.

### 168 Upstream pnpm TypeScript pnpmfile support

Status:
holds.
`.pnpmfile.mjs` is still the workaround and no upstream link is recorded in the repository.
Evidence:
the issue's own reader verification against pnpm HEAD.
Loss:
time and upstream waiting;
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 171 TS2677 on complex conditional type predicates

Status:
no longer holds.
The example symbol `maybeAsyncSchemaIsSchemaAsync` is gone from the tree,
`module/es` moved to `package-paused/module/es` at `73997634ea`,
and the guidance the issue asked for is documented at `doc/troubleshooting/typescript.md:77-153`.
Evidence:
reader's observation of history and the present doc.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
part of the module-es cluster with 172,
179 to 183,
210,
211 and 233,
but distinct.

### 172 Runtime validation against type-guard footguns

Status:
holds.
No shared `guardedIs`,
`isPlainObject` or `hasShape` utility exists,
and the target package is in `package-paused/module/es`.
Evidence:
plan from triage.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
blocked on the same round-2 planning as 171,
179 to 183 and 210,
but distinct.

### 173 Branch strategy and triage of issue 15

Status:
holds.
Issue 15 is still open with only the `difficulty:not-applicable` label,
no dev/main branch strategy is documented,
and direct commits to `main` remain the practice.
Evidence:
reader's observation.
Loss:
contributor time;
nothing a user meets.
Later change:
none of the three.
Other issue:
not the same as 175,
which depends on the strategy.

### 175 Enforce branch protection on main

Status:
holds.
Branch protection on `main` exists with stale required checks,
no required status checks,
no linear-history requirement,
no pull-request requirement,
and no AGENTS.md description,
so CI is not a gate.
Evidence:
reader's query of the GitHub branch protection API.
Loss:
an untested push can reach main;
a wrong result a user can meet.
Later change:
none of the three.
Other issue:
none.

### 179 String helpers for module-es

Status:
holds.
No shared `kebabCase`,
`snakeCase`,
`slugify` or case-conversion package exists;
the proposed home `package-paused/module/es` is paused,
though `package/agent-harness-shared/truncate` exists separately.
Evidence:
reader's observation.
Loss:
time;
nothing a user meets.
Later change:
none of the three.
Other issue:
part of the module-es cluster,
but distinct.

### 180 Number helpers for module-es

Status:
holds.
`lerp`,
`formatPercent` and `formatOrdinal` have no shared home,
and the target package is paused.
Evidence:
reader's observation.
Loss:
time;
nothing a user meets.
Later change:
none of the three.
Other issue:
part of the module-es cluster,
but distinct.

### 181 Date helpers for module-es

Status:
holds.
No shared `formatDate`,
`parseDate`,
`addDays` or `diffDays` package exists,
and the target package is paused.
Evidence:
reader's observation.
Loss:
time;
nothing a user meets.
Later change:
none of the three.
Other issue:
part of the module-es cluster,
but distinct.

### 182 URL helpers for module-es

Status:
holds.
No shared URL helper package exists,
and the target package is paused.
Evidence:
reader's observation.
Loss:
time;
nothing a user meets.
Later change:
none of the three.
Other issue:
part of the module-es cluster,
but distinct.

### 183 Functional composition helpers for module-es

Status:
holds in part.
`pipe` and `piped` live in `package/pipe/core`,
`memoize` and `memoizeAsync` live in `package/kv-store/memoize`,
but `curry`,
`debounce` and `throttle` remain unshipped,
and the target package is paused.
Evidence:
reader's observation.
Loss:
time;
nothing a user meets.
Later change:
none of the three.
Other issue:
part of the module-es cluster,
but distinct.

### 186 Sanitize SVG before assigning to innerHTML

Status:
holds.
`package/doodle-widget/app/src/client/background.ts:33` still assigns `svgMarkup` to `overlay.innerHTML`,
and no sanitizer exists in the package;
the linked CodeQL alerts 177,
178 and 281 read `fixed` while the code is unchanged.
Evidence:
reader's observation in the issue comment (the upload path is reachable).
Loss:
a stored cross-site-scripting risk a user can meet through an uploaded SVG.
Later change:
none of the three.
Other issue:
not the same as 313,
which is another doodle-widget bug.

### 187 Fix decodeXmlEntities order in the S3 adapter

Status:
holds.
`package-paused/webapp-forge/server/src/storage/adapter-s3.ts:219` still replaces `&amp;` first;
alert 293 reads `fixed` but the code is unchanged and the package is paused.
Evidence:
reader's observation.
Loss:
nothing a user meets today;
a wrong decode for double-encoded input if resumed.
Later change:
none of the three.
Other issue:
none.

### 188 Validate origin in messages-demo workers

Status:
holds.
`package-paused/webapp-content/messages-demo/src/client/composer.worker.ts:143` and the buffer worker register `message` listeners without an origin check;
alerts 282 and 283 read `fixed` and the package is paused.
Evidence:
reader's observation.
Loss:
nothing a user meets today;
a cross-origin message risk if resumed.
Later change:
none of the three.
Other issue:
none.

### 189 Validate owner and repo before deriving filesystem paths

Status:
holds.
`package-paused/webapp-forge/server/src/lib/git-config.ts:54` still joins `owner` and `repo` without validation;
alerts 295,
296,
297,
300 and 322 read `fixed` and the package is paused.
Evidence:
reader's observation.
Loss:
nothing a user meets today;
a path-traversal risk if resumed.
Later change:
none of the three.
Other issue:
none.

### 190 Harden the editord token file

Status:
holds.
`package-paused/desktop-daemon/editord/src/server/operations/token-file.ts` still uses `stat`,
`readFile` and `writeFile` without `O_EXCL`;
alerts 213,
218 and 219 read `fixed` and the package is paused.
Evidence:
reader's observation.
Loss:
nothing a user meets today;
a local symlink risk if resumed.
Later change:
none of the three.
Other issue:
none.

### 191 Document and harden editord's spawn surface

Status:
holds.
`resolve-fs-id.ts` and `spawn-detached.ts` in the paused editord have no `driveRoot` validation or spawn audit log,
and the threat-model decision is still open;
alert 207 reads `fixed`.
Evidence:
plan and maintainer decision request.
Loss:
nothing a user meets today;
a decision and risk if resumed.
Later change:
none of the three.
Other issue:
none.

### 192 Dismiss SSRF false positives in the done AI client

Status:
no longer holds.
Alerts 336 and 203 both read `fixed` when read through the GitHub API on 2026-12-15;
the client still reads `CHAT_COMPLETIONS_URL` at `package/done/app/src/lib/ai/client.ts:45`.
Evidence:
reader's query of the code-scanning alerts API.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
not the same as 193,
which covers other alerts and files.

### 193 Dismiss intentional file and http flows

Status:
no longer holds.
Alerts 323,
290 and 289 all read `fixed` on 2026-12-15;
`package/config/tofu/src/fetch_tor_relays.ts` still caches to `CACHE_FILE` and `morph-compact` is paused.
Evidence:
reader's query of the code-scanning alerts API.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
not the same as 192.

### 194 Add sha256 verification to mvm image pull

Status:
holds.
`package/mvm/cli/src/image.ts` downloads with `downloadIfMissing` and has no digest or checksum verification;
the WinFsp and Mise download paths named in the comment are likewise unverified;
alerts 223 and 241 read `fixed`.
Evidence:
reader's observation.
Loss:
supply-chain risk from an unexpectedly changed artifact;
nothing a user meets in a normal run.
Later change:
none of the three.
Other issue:
none.

### 196 Simplify the rss ignore handler

Status:
holds in part.
The `exists` probe is gone from `package/rss/app/src/handler.ts`,
but lines 222-232 still `mkdir` and write an empty file before appending;
alerts 216 and 217 read `fixed`.
Evidence:
reader's observation.
Loss:
a harmless race;
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 197 Pin Dockerfile base images and apt packages

Status:
holds in part.
Root `Dockerfile` is gone;
`playwright.Dockerfile:13` pins its `FROM` by digest and pins the bun archive,
but line 15 still runs `apt-get install -y unzip` unpinned with no exception comment;
`package-paused/webapp-forge/stress/garage.Dockerfile:11` still uses a floating tag;
Scorecard alerts 102,
292 and 90 read `fixed`.
Evidence:
reader's observation.
Loss:
a moving apt package in a dev image;
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 199 Automated translation pipeline from en to ca

Status:
cannot tell.
The issue body is empty,
with no description,
acceptance criteria or comments;
`package/ssg/aquati.cat/src/i18n/ca` and the `package/translation-repair` packages exist,
but nothing ties a pipeline to this issue.
Evidence:
cannot tell;
the issue text is missing.
Loss:
cannot tell.
Later change:
none of the three.
Other issue:
none.

### 200 Forbidden-strings rule for em-dash regressions

Status:
holds.
No forbidden-strings rule or builtin rule covers em-dash or en-dash;
`package/forbidden-strings/cli/data/builtin-rules.txt` has no such entry,
and only the prose rule `WR2` in AGENTS.md forbids them.
Evidence:
reader's observation.
Loss:
regressions can land;
nothing a user meets.
Later change:
none of the three.
Other issue:
not the same as 167.

### 201 Migrate exa-search from Exa to Linkup

Status:
holds.
`package-paused/webapp-search/exa-search` is paused and still Exa-branded;
`package/search-fetch` uses Linkup for a different Pi and MCP surface.
Evidence:
reader's observation.
Loss:
nothing a user meets today;
the feature request stays unbuilt.
Later change:
none of the three.
Other issue:
none.

### 203 Investigate removed @types peerDependencies in config-typescript

Status:
no longer holds.
Commit `4cdff544b1` records the intent in its message (overreach for a shared tsconfig),
and `1d638a6d60` replaced `@types/bun` with `@types/node`.
Evidence:
reader's observation of the commit history.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
related to 204 (same config-typescript investigation),
but distinct.

### 204 pnpm hoists config-typescript but skips the consumer symlink

Status:
holds.
`package/figma/to-penpot/package.json` declares `config-typescript` as `workspace:*`,
the lockfile records the link,
and `package/figma/to-penpot/node_modules/@monochromatic-dev` still lacks it,
while the root `node_modules` has it.
Evidence:
a real run met the failure (`pnpm publish` and the later `pnpm pack` reproduction in the comment).
Loss:
a public package publish can fail;
the release process meets a wrong result.
Later change:
none of the three.
Other issue:
related to 203,
but distinct.

### 206 Harden config-oxlint-stylistic newline list rules

Status:
no longer holds.
`package/oxlint-plugin/stylistic/src/rule/` has the listed per-line rules
(param,
argument,
array element,
object property,
destructure,
import,
export,
type property and tuple),
backed by `needsPerLineFix` and `checkItemsPerLine`.
Evidence:
reader's observation of the present source.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 210 Round 2 planning for module-es split destinations

Status:
holds.
`package-paused/module/es` is paused after `73997634ea`;
some later split packages landed (`pipe`,
`array-at`,
`throws`,
`or-throw`),
but the round-2 destination plan has no decision and no comments.
Evidence:
plan.
Loss:
time;
blocks 171 to 183 and 233;
nothing a user meets.
Later change:
none of the three.
Other issue:
distinct from 211 (round 1) and 233 (classification).

### 211 Round 1 split implementation

Status:
no longer holds.
The packages named in the checklist exist as active workspace packages
(`package/kv-store/core`,
`package/kv-store/memoize`,
`package/async-iter/core`,
`package/observable/core`),
and `module/es` moved to `package-paused/module/es` at `73997634ea`.
Evidence:
reader's observation of the present tree.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
followed by 210,
but distinct.

### 212 Fix runtime-export build drift and document tsdown exceptions

Status:
no longer holds.
tsdown was removed on 2026-07-15,
recorded as completed in `doc/planning/tsdown-removal.md` and merged at `3a5fe22e63`;
no active `package.json` names tsdown,
and the named manifests now point at matching `.mjs` output,
for example `package/hyperscript/core/package.json:7`.
Evidence:
reader's observation.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
related to its follow-up 239,
but distinct.

### 213 Improve optionality lint rules no-nullish-union and no-optional-escape

Status:
holds.
Both rules exist at `package/oxlint-plugin/no-restricted-syntax/src/rule/`,
but neither has a `no-disable-` companion and the improvements in `doc/research/optionality-enforcement.md` are unbuilt.
Evidence:
reader's observation and the research note.
Loss:
nothing a user meets;
a lint bypass remains.
Later change:
none of the three.
Other issue:
none.

### 215 Audit absence sentinels across packages

Status:
holds.
The audit has no record of completion,
and `package` still holds 670 `?? 0`,
`?? -1` or `=== -1` occurrences;
the named viewer is in `package-paused/dev-script/inference-canary-viewer`.
Evidence:
plan.
Loss:
nothing a user meets;
the audit work remains.
Later change:
none of the three.
Other issue:
none.

### 218 Add a Security model section to the forbidden-strings README

Status:
no longer holds.
`package/forbidden-strings/cli/README.md:672` has a `## Security model` section.
Evidence:
reader's observation.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 219 Bound per-file memory during forbidden-strings --all

Status:
holds.
`package/forbidden-strings/cli/src/lib.rs` still reads whole files with `read_to_end` around lines 601 to 614,
and the parallel walk keeps one large file per thread.
Evidence:
reader's observation.
Loss:
memory exhaustion on a large tracked file;
nothing a user meets in normal runs.
Later change:
none of the three.
Other issue:
none.

### 221 Declare the forbidden-strings MSRV and fill crate metadata

Status:
holds.
`package/forbidden-strings/cli/Cargo.toml` has no `rust-version`,
`authors` or `documentation` fields.
Evidence:
plan and reader's observation.
Loss:
time;
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 222 Add a CHANGELOG to forbidden-strings

Status:
holds.
No CHANGELOG file exists under `package/forbidden-strings`.
Evidence:
plan and reader's observation.
Loss:
consumer time;
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 223 Write the forbidden-strings semver stability policy

Status:
holds.
The README has no semver or stability policy section.
Evidence:
plan and reader's observation.
Loss:
consumer uncertainty;
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 224 Fix forbidden-strings rule-loading and CLI foot-guns

Status:
holds in part.
The 2026-07-17 comment records items 14,
16 and 17 fixed;
item 15 remains (`--all` with positionals is still accepted),
and item 18 remains at `package/forbidden-strings/cli/src/startup_work.rs:86`,
which calls `list_files(".")`.
Evidence:
reader's observation of the present source and the comment.
Loss:
a CLI user can silently lose positional arguments;
a wrong result a user meets.
Later change:
none of the three.
Other issue:
none.

### 225 Fix forbidden-strings README links and add install docs

Status:
holds in part.
The stale `TROUBLESHOOTING.resharp.md` pointer is gone and attestation verification is described around line 869,
but the README still lacks `cargo install` and prebuilt archive download install docs.
Evidence:
reader's observation.
Loss:
consumer time;
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 227 Add scheduled fuzz-smoke and advisory jobs for forbidden-strings

Status:
holds.
No workflow runs a fuzz-smoke job or `cargo audit` or `cargo deny`;
the schedules are only `cache-prune`,
`codeql`,
`push-checks` and `scorecard`.
Evidence:
reader's observation.
Loss:
security regressions go unnoticed;
nothing a user meets immediately.
Later change:
none of the three.
Other issue:
none.

### 228 Caller-side sorting guidance and a perf-regression guard

Status:
holds in part.
The README gives caller-side sorting guidance at line 659,
but `PERF.md` is still hand-maintained with no perf task or guard in `package/forbidden-strings/cli/mise.toml` or `task.ts`.
Evidence:
reader's observation.
Loss:
time and a silent performance regression risk;
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 229 forbidden-strings 1.0 scope decisions

Status:
holds.
`doc/todo/forbidden-strings.1.0.md` still carries the open decisions,
and the crate is at 0.6.2.
Evidence:
plan.
Loss:
the 1.0 release waits;
time.
Later change:
none of the three.
Other issue:
none.

### 230 Review the rebuilt generalize-ssg draft plan

Status:
holds.
`doc/audit/generalize-ssg-plan.md` and `package/ssg/aquati.cat/TODO.generalize-ssg.draft.md` exist,
and the draft still lists open decisions at line 385;
no review decision is recorded.
Evidence:
plan and the draft.
Loss:
the generalize-ssg work waits;
time.
Later change:
none of the three.
Other issue:
none.

### 232 Review the lint-shortcut guardrail draft

Status:
holds.
`doc/planning/lint-shortcut-guardrail.draft.md` still says draft for review and not built,
and the guardrail handler has no suppression detector.
Evidence:
plan.
Loss:
agents can bypass lint through suppressions;
nothing a user meets directly.
Later change:
none of the three.
Other issue:
none.

### 233 Classify lost module-es utilities

Status:
holds.
The maintainer decision has no comments and no resolution,
and `package-paused/module/es` is paused.
Evidence:
plan and reader's observation.
Loss:
time;
blocks consumer migration.
Later change:
none of the three.
Other issue:
related to 210 and 183,
but distinct.

### 239 Classify missing-tsdown entrypoint exceptions

Status:
no longer holds.
tsdown was removed on 2026-07-15 (`doc/planning/tsdown-removal.md`,
merge `3a5fe22e63`),
so the missing-tsdown classification is moot.
Evidence:
reader's observation.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
follow-up of 212,
but distinct.

### 241 Migrate the troubleshooting corpus to the new vocabulary

Status:
holds.
37 files under `doc/troubleshooting` still use `Why we do not file this upstream`,
and 35 still say five constraints (measured with `rg -l` on the present tree).
Evidence:
reader's measurement.
Loss:
reader time and inconsistent docs;
nothing a user meets directly.
Later change:
none of the three.
Other issue:
none.

### 244 Ban nullish default masking and convert property readers

Status:
holds.
The TypeScript `getJsonProperty` and `getTomlProperty` readers are gone with the file-enforcer Rust rewrite,
but no lint rule bans `?? '<default>'` masking has been added.
Evidence:
reader's observation.
Loss:
a lint gap;
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 249 Add a Windows CI smoke job that runs mise tasks

Status:
holds.
The two `windows-latest` jobs in `.github/workflows/push-checks.yml` run only evidence scripts,
not build,
test or lint tasks,
and CI now runs the mise-free `task-run` CLI from `.github/actions/task-cli-setup`.
Evidence:
reader's observation.
Loss:
a task broken under `cmd /c` ships unnoticed;
time.
Later change:
none of the three.
Other issue:
none.

### 250 Eliminate per-package mise extends boilerplate

Status:
holds.
252 active package `mise.toml` files still carry `extends =` lines,
and no WT-B merge or decision record exists.
Evidence:
real run met (the prototypes and their measurements in the issue and vote).
Loss:
maintenance time;
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 257 Remove the Slint experimental feature flag

Status:
holds.
`package/music-player/desktop-app/mise.toml:47` still sets `SLINT_ENABLE_EXPERIMENTAL_FEATURES = "internal-types"`,
and `package/music-player/desktop-app/ui/folders.slint:240` uses `FlexboxLayout`.
Evidence:
reader's observation.
Loss:
time;
the build depends on an experimental flag.
Later change:
none of the three.
Other issue:
none.

### 259 Track catalog-tighten lint cleanup separately

Status:
cannot tell.
The package moved to `package/dependency-catalog/cli-tighten`,
and this reading runs no lint,
so whether its lint is clean is missing evidence;
three justified suppression comments exist in its source.
Evidence:
cannot tell;
a lint run is missing.
Loss:
lint debt if any;
time.
Later change:
none of the three.
Other issue:
none.

### 260 catalog-tighten support for Bun catalogs

Status:
holds.
The package reads only the pnpm default catalog,
and `package/dependency-catalog/cli-tighten/README.md:187` says the other managers are tracked separately.
Evidence:
plan.
Loss:
feature gap;
time.
Later change:
none of the three.
Other issue:
not the same as 261,
262,
263 or 264.

### 261 catalog-tighten support for Yarn Berry catalogs

Status:
holds.
The shared reader in `package/dependency-catalog/core-pnpm` reads `pnpm-workspace.yaml` only.
Evidence:
plan.
Loss:
feature gap;
time.
Later change:
none of the three.
Other issue:
not the same as 260,
262,
263 or 264.

### 262 catalog-tighten support for Deno catalogs

Status:
holds.
No Deno catalog support exists in `package/dependency-catalog`.
Evidence:
plan.
Loss:
feature gap;
time.
Later change:
none of the three.
Other issue:
not the same as 260,
261,
263 or 264.

### 263 catalog-tighten support for vlt catalogs

Status:
holds.
No vlt catalog support exists in `package/dependency-catalog`.
Evidence:
plan.
Loss:
feature gap;
time.
Later change:
none of the three.
Other issue:
not the same as 260 to 262 or 264.

### 264 Consolidate the catalog reader

Status:
no longer holds.
The shared reader landed as `package/dependency-catalog/core-pnpm`,
with `parseCatalogFromYaml` and `readCatalogFile` consumed by both
`package/dependency-catalog/cli-tighten/src/index.ts` and `package/dependency-catalog/cli-cube/src/catalog.ts`.
Evidence:
reader's observation.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
related to 260 to 263,
but distinct.

### 272 Build a minimal nested Wayland session

Status:
no longer holds.
The tool exists at `package/nested-wayland-session/cli`,
with `doc/decision/nested-wayland-session.md` and a music-player smoke task at
`package/music-player/desktop-app/task.ts`;
the hardening comment's peer-identity check on the control socket is still absent in `control.rs`.
Evidence:
reader's observation.
Loss:
nothing a user meets now;
the hardening comment remains open.
Later change:
none of the three.
Other issue:
none.

### 275 Build a remote MCP artifact materializer proxy

Status:
holds.
No artifact materializer exists under `package/mcp`;
only the mvm and stdio MCP packages are present.
Evidence:
plan and reader's observation of the workflow friction.
Loss:
agent time copying screenshots;
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 276 Absorb text-scan into purposeful packages

Status:
holds.
`package/agent-harness-shared/text-scan` still exists as a holding package,
and its README names issue 276 for the long-term split.
Evidence:
reader's observation and plan.
Loss:
time and duplication;
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 281 Penpot unit tests require untracked external fixtures

Status:
no longer holds.
Commit `739121b461` rewrote the unit suite against shared catalogue fixtures;
`package/figma/to-penpot/src/index.unit.test.ts` has no external Seafile fixture path.
Evidence:
a real run met the failure when the issue was reproduced on 2026-10-04.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 282 Refresh the root package inventory and counts

Status:
no longer holds.
`README.md:3` now says 148 workspace packages plus 18 standalone Rust crates,
the highlights no longer carry the stale rule or line counts,
and the structure section names the current categories.
Evidence:
reader's observation of the present README.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 283 Align paused and deprecated instructions and metadata

Status:
holds.
`doc/howto/deprecate-package.md:42` still says both deprecated and active globs appear in the workspace,
and `package-paused/README.md` still omits `dev-script/inference-canary`,
`dev-script/inference-canary-viewer` and `module/es`.
Evidence:
reader's observation.
Loss:
contributor time;
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 285 Document the oxlint-no-restricted-syntax fixture corpus

Status:
holds.
`package/test-fixture/oxlint-no-restricted-syntax/README.md` does not exist.
Evidence:
reader's observation.
Loss:
contributor time;
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 286 Enforce npm license metadata and generated texts

Status:
holds in part.
`package/claude-code-plugin/statusline/LICENSES` now exists,
but `package/pi-plugin/*` packages still lack `license` and `LICENSES`,
and `package/agent-harness-shared/model-selection/package.json` and `package/figma/to-penpot/package.json` still lack `license`.
Evidence:
a real run met the stale generated output in the 2026-07-09 comment.
Loss:
publishing metadata is incomplete;
time.
Later change:
none of the three.
Other issue:
none.

### 288 Fix broken internal links and validate Markdown targets

Status:
holds in part.
The four named links are fixed or gone (README points at `LICENSE`,
`doc/troubleshooting/README.md` no longer links `configuration.md`,
and the other two targets are absent),
but `monochromatic-lint.config.jsonc` has no rule validating local link targets.
Evidence:
reader's observation.
Loss:
broken links can recur;
reader time.
Later change:
none of the three.
Other issue:
not the same as 289.

### 289 Repair malformed fenced blocks

Status:
holds.
`package/test-harness/core/README.md` still opens a four-backtick fence at line 141 that closes at 362,
hiding headings at lines 176 to 292;
`doc/limitation/glm.md` opens one at 22 and closes at 106,
hiding headings at lines 48 to 76;
`package/terminal-exec/cli/README.md` is fixed.
Evidence:
reader's observation.
Loss:
readers meet hidden sections and broken docs.
Later change:
none of the three.
Other issue:
not the same as 288.

### 290 Remove completed handovers and contradictory progress state

Status:
holds in part.
Two handovers were deleted from `main` by `2dab57745b`,
but `doc/handover/ts-index-imports-build-all.md:1046` still has `Close-out TODO (not yet done)`
beside the `Gate RESULT (all green)` section at line 1052.
Evidence:
reader's observation.
Loss:
contradictory instructions mislead agents;
time.
Later change:
none of the three.
Other issue:
none.

### 292 Migrate rss to Feedsmith RssFeed and AtomFeed

Status:
no longer holds.
`package/rss/app/src/feed.ts` and `item.ts` use `RssFeed` and `AtomFeed`;
no old `Rss.` or `Atom.` namespace remains in the package.
Evidence:
a real run met the lint failure when the issue was reproduced.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
not the same as 316 (another rss bug).

### 293 Report semantic breaks at their source position

Status:
no longer holds.
The TypeScript markdown-lint package is gone;
the rule now lives at `package/linter/monochromatic-lint/src/markdown_semantic_breaks.rs`,
whose doc says it reports missing line breaks at their insertion points (lines 107 to 110).
Evidence:
a real run met the diagnostic offset bug in the issue's reproduction.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
not the same as 294.

### 294 Clear the semantic-line-breaks migration debt

Status:
no longer holds.
Bulk commits such as `20ee878b73` joined the no-boundary breaks across the corpus,
and `markdown/semantic-line-breaks` is enabled in `monochromatic-lint.config.jsonc:403`.
Evidence:
a real run met the failing corpus when the issue's command was run.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
not the same as 293.

### 295 Bring electron-counter styles.css under stylelint

Status:
no longer holds.
`package/electron-infra/app-counter/src/styles.css` uses hsl colors and logical properties,
with no `px`,
`rgba` or numeric font weights found,
after commit `d841837e16`.
Evidence:
a real run met the stylelint errors in the issue.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
not the same as 296 or 311.

### 296 Bring file-manager-electron styles.css under stylelint

Status:
holds.
`package/file-manager/variant-electron/src/styles.css` still has 22 `px` or `rgba` occurrences.
Evidence:
a real run met the stylelint errors in the issue.
Loss:
the root stylelint gate fails;
contributor time.
Later change:
none of the three.
Other issue:
not the same as 295 or 311.

### 297 Pin matrix runtime installers and container images

Status:
holds in part.
`package/test-harness/core-matrix/src/runtime.ts:23-27` verifies Node against `chromapm.lock.json`,
but lines 43 and 44 still pipe the Bun and Deno installer scripts to a shell,
and `container.ts` still appends `:latest` for distros without a tag.
Evidence:
reader's observation.
Loss:
a compromised installer or image runs in tests;
nothing a user meets.
Later change:
none of the three.
Other issue:
not the same as 298.

### 298 Run matrix containers with a read-only mount and least privilege

Status:
holds.
`package/test-harness/core-matrix/src/container.ts:392-404` mounts the checkout without `:ro`,
allows the root user and a passwordless sudo alternate,
and sets no cap drop or no-new-privileges,
though cell limits are set.
Evidence:
reader's observation.
Loss:
a container can modify the host checkout;
a wrong result a user could meet through a damaged tree.
Later change:
none of the three.
Other issue:
not the same as 297.

### 299 Pin root mise tools and remove upgrade-on-enter

Status:
no longer holds.
`chromapm` replacing `mpm-shadow` overtook it:
`mise.toml` has no `= "latest"` entries,
and the bootstrap is `chromapm:install` installing versions from `chromapm.lock.json` (`mise.toml:60-61`).
Evidence:
reader's observation of the present configuration.
Loss:
nothing a user meets.
Later change:
overtaken by `chromapm` replacing `mpm-shadow`.
Other issue:
related to 300,
but distinct.

### 300 Pin Node, pnpm, Rust and toml-test in workflows

Status:
no longer holds.
`chromapm` replacing `mpm-shadow` overtook it:
workflows use `.github/actions/task-cli-setup` and `.github/actions/rust-toolchain-setup`,
which install Node,
pnpm and Rust from `chromapm.lock.json`,
and no workflow names `@latest` or `toml-test`.
Evidence:
reader's observation of the workflows.
Loss:
nothing a user meets.
Later change:
overtaken by `chromapm` replacing `mpm-shadow`.
Other issue:
related to 299,
but distinct.

### 301 Validate every vmsync VM name before deriving paths

Status:
holds.
`validateName` is defined at `package/vmsync/cli/src/config.ts:172`,
but only `package/vmsync/cli/src/import.ts:244` calls it;
`vmDir` and `vmConfigPath` do not validate.
Evidence:
reader's observation.
Loss:
a bad VM name can escape the managed root;
a wrong result a user can meet.
Later change:
none of the three.
Other issue:
none.

### 303 Make buildAndTest build every package in a multi-file request

Status:
holds.
`mise.toml` `buildAndTest` derives the build target from `args[0]` only (around lines 1056 to 1066),
while `runTestFiles` runs every supplied path.
Evidence:
reader's observation.
Loss:
a multi-package test request builds only the first package;
a wrong result a developer meets.
Later change:
none of the three.
Other issue:
not the same as 304,
305 or 310.

### 304 Replace watch:test:unit's one-process-per-file fanout

Status:
holds.
`mise.toml` around lines 1025 to 1029 still spawns one `node --watch` per discovered test file,
excluding paused and deprecated paths but with no process bound.
Evidence:
reader's observation.
Loss:
memory and process slots;
contributor time.
Later change:
none of the three.
Other issue:
not the same as 303,
305 or 310.

### 305 Make the root test aggregate invoke package test suites

Status:
no longer holds.
Commit `f7fcc4aa5d` makes the root `test` task run `test:packages`,
which fans out every active package's own test task (`mise.toml`).
Evidence:
reader's observation of the present task.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
not the same as 303,
304 or 310.

### 306 Build selected npm packages before packing or uploading

Status:
holds in part.
`.github/workflows/npm-release.yml:145-146` builds the publish plan before packing,
but the automated tarball inspection and packed-tarball import smoke test named in the 2026-09-06 comment are still absent.
Evidence:
a real run met the missing build output when the issue's dry run was done.
Loss:
a bad tarball can publish;
the release process meets a wrong result.
Later change:
none of the three.
Other issue:
none.

### 309 Fetch and verify the before SHA before Cargo bump detection

Status:
no longer holds.
`package/crate-release/cli/bin/detect-publish-state.ts` supplies `ensureCommit`,
and `package/crate-release/cli/src/detect-publish-state.ts:351-357` fetches the before commit and fails closed when it cannot be read;
the workflow checks out with `fetch-depth: 2`.
Evidence:
reader's observation.
Loss:
nothing a user meets.
Later change:
none of the three.
Other issue:
none.

### 310 Scope Playwright discovery to active packages

Status:
holds in part.
`playwright.e2e.config.ts` now sets `testDir: './package'`,
but `playwright.browser.config.ts` still lists `module/es/src/**/*.browser.test.ts`,
which matches nothing because `module/es` is in `package-paused/module/es`.
Evidence:
reader's observation.
Loss:
silent browser coverage loss;
contributor time.
Later change:
none of the three.
Other issue:
not the same as 303,
304 or 305.

### 311 Bring file-manager-sticky-flow.html under stylelint

Status:
holds.
`doc/audit/file-manager-sticky-flow.html` still carries about 30 `px` occurrences and root stylelint covers `*.html`,
with no exclusion decision recorded.
Evidence:
a real run met the stylelint errors in the issue.
Loss:
the root stylelint gate fails;
contributor time.
Later change:
none of the three.
Other issue:
not the same as 295 or 296.

### 312 Replace the self-referential --medium color token in done

Status:
holds.
`package/done/app/src/client/styles-tokens.ts:69` and `package/done/variant-postcss/src/client/styles.css:42` still declare `--medium: var(--medium)`,
and the built artifact still contains the cycle at `package/done/variant-postcss/dist/css/styles.css:42`.
Evidence:
a real run met the built artifact state cited in the issue.
Loss:
a wrong color a user meets in both done variants.
Later change:
none of the three.
Other issue:
not the same as 315,
318 or 319.

### 313 Parse percentage positions in doodle-widget text export

Status:
holds.
`package/doodle-widget/app/src/client/export-text-config.ts:170-172` still computes fractions with `Number(raw.insetInlineStart)` divided by the percent divisor,
so a `%` string yields `NaN`.
Evidence:
a real run met the `NaN` check in the issue.
Loss:
a wrong export a user meets in SVG,
PNG and PDF.
Later change:
none of the three.
Other issue:
not the same as 186.

### 314 Remove the overflow-wrap fallback from syllable-break-demo columns

Status:
holds.
`package/syllable-break-demo/app/src/styles.ts:205` still sets `overflow-wrap: break-word` on `.output-box`,
with only `.plain` resetting it at line 220.
Evidence:
reader's observation.
Loss:
a wrong demonstration result a reader meets.
Later change:
none of the three.
Other issue:
none.

### 315 Preserve the /u/<user-id>/ base path in done

Status:
holds.
`package/done/app/src/client/task-details.ts` still uses origin-root `/api/tasks/...` paths,
no base-path handling exists in the clients or pages,
and `package/done/app/SPEC.md:23-42` still requires the `/u/<user-id>/` prefix.
Evidence:
reader's observation.
Loss:
a wrong result a user meets under the specified deployment.
Later change:
none of the three.
Other issue:
not the same as 312,
318 or 319.

### 316 Keep linkless rss items from resolving # to the reader URL

Status:
holds.
`package/rss/app/src/html-item.ts:79-80` still renders a linkless title with `href: item.link ?? '#'`.
Evidence:
a real run met the runtime URL and validation check in the issue.
Loss:
a wrong ignore record a user meets on repeated views.
Later change:
none of the three.
Other issue:
not the same as 292.

### 317 Scope file-manager electron global shortcuts away from native controls

Status:
holds.
`package/file-manager/variant-electron/src/renderer-keys.ts:357` still installs the keydown listener on `globalThis`,
and `handleStripKey` at line 289 calls `preventDefault` without examining `event.target`.
Evidence:
reader's observation.
Loss:
a wrong result a keyboard user meets on native close buttons.
Later change:
none of the three.
Other issue:
none.

### 318 Make done task cards valid keyboard-operable list items

Status:
holds.
`package/done/app/src/client/inbox-builders.ts:69-110` still appends `task-card` and `div.task-children` directly to a `ul`,
and `package/done/app/src/client/lib/task-card.ts:132-158` opens a task only from a `div.row` click.
Evidence:
reader's observation.
Loss:
keyboard and screen-reader users cannot open task details;
a wrong result a user meets.
Later change:
none of the three.
Other issue:
not the same as 319 or 315.

### 319 Expose section-heading as an accessible disclosure in done

Status:
holds.
`package/done/app/src/client/component/section-heading.ts:110-120` still attaches the click handler only to a `.heading` div,
with no button semantics or `aria-expanded`.
Evidence:
reader's observation.
Loss:
keyboard and screen-reader users cannot toggle sections;
a wrong result a user meets.
Later change:
none of the three.
Other issue:
not the same as 318 or 315.
