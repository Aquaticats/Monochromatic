# Open issues outside the 2026-10-31 review, part 09 of 12

This file reads 95 open issues not filed by the 2026-10-31 whole-repository review
against the tree at `origin/main` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.
Its evidence is the issue snapshots under `keep/issue-snapshots-2026-12-15/`
and path and line measurements recorded under the same `keep/` folder.

## Counts

- Status `holds`: 83.
- Status `no longer holds`: 12.
- Status `cannot tell`: 0.
- Met by a real run: 4.
- Reader's observation: 82.
- Plan waiting on an owner decision: 9.
- Overtaken by one of the three later changes: 0.
- Loss `time`: 34.
- Loss `work`: 16.
- Loss wrong result a user meets: 33.
- Loss nothing now: 12.
- Entries naming another issue in `Duplicate`: 25.

## Entries

### 1475: oxlint block-tag sets duplicated

- Status:
  no longer holds;
  `BLOCK_TAG_NAMES` lives once in `package/oxlint-plugin/shared/src/block-tag-names.ts` and `tokenEnd` once in `token-end.ts` (commit `19540e4b0b`).
- Met:
  reader's observation (probe compared the two sets).
- Loss:
  nothing now;
  while open it cost time through drift between two copies.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1476: oxlint plugin sources omit region markers

- Status:
  holds in part;
  the cited modules now carry markers,
  and 28 unit test files over 200 lines still carry none,
  out of 454 plugin TypeScript files.
- Met:
  reader's observation (file scan).
- Loss:
  time,
  because wayfinding in large test modules stays absent.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1480: tsdoc README title and source list stale

- Status:
  holds;
  `package/oxlint-plugin/tsdoc/README.md` still titles itself `# config-oxlint-tsdoc` and its Source files list still omits `param-validation.ts`,
  `returns-description.ts`,
  and `node-extraction.ts`.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  because a reader cannot match the README to the package or find those helpers.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1481: prefer-readonly-parameter-type comment uses relative position

- Status:
  holds;
  the comment at `package/oxlint-plugin/prefer-readonly-parameter-type/src/index.ts:103` still opens `Beside it, and for the same reason.`.
- Met:
  reader's observation.
- Loss:
  time,
  because the reader must infer the referent.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1487: pi-plugin classic for loops lack justification

- Status:
  holds;
  classic `for (let` loops remain across `package/pi-plugin`,
  for example `model-retirement/src/retirement-order.ts:170` and `:226` and `id-tokens.ts:405`.
- Met:
  reader's observation (search and static read).
- Loss:
  time,
  through style drift.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same rule in other trees:
  1623, 1625.

### 1488: search-fetch tool factories duplicated registration

- Status:
  no longer holds;
  one `createLinkupTool` factory now owns the registration shape and both tools call it (commit `da1cfa8da2`).
- Met:
  reader's observation.
- Loss:
  nothing now;
  while open it risked drift between two execute contracts.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1489: terminal-title TSDoc dangling fragment

- Status:
  holds;
  `package/pi-plugin/terminal-title/src/title-builder.ts:72` still carries `selected registry formatter behavior against tool arguments`.
- Met:
  reader's observation.
- Loss:
  time,
  from a stray TSDoc paragraph.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1490: agent-settled-notification fake Pi harness duplicated

- Status:
  no longer holds;
  the unit tests and verify scripts import `createFakeExtensionHost` from `package/pi-plugin/agent-settled-notification/src/test-fixtures.ts` (commits `f993e129cb`,
  `9ff2fb5558`).
- Met:
  reader's observation.
- Loss:
  nothing now;
  while open the copies already disagreed on error text.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1494: agent-settled-notification example names packages path

- Status:
  no longer holds;
  `package/pi-plugin/agent-settled-notification/src/index.ts` is 62 lines and carries no `packages/` example,
  and the package tree uses `package/`.
- Met:
  reader's observation.
- Loss:
  nothing now;
  while open a copied example failed to load.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same stale-path class as 1618, 1626.

### 1497: model-selection README documents missing subpaths and peers

- Status:
  no longer holds;
  the README at `package/agent-harness-shared/model-selection/README.md` now states the manifest exposes only root and `/ts`,
  that the package has no Pi dependencies,
  and that the former helper moved to `src/token-estimate.ts`.
- Met:
  reader's observation.
- Loss:
  nothing now;
  while open consumers followed paths the manifest did not export.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1498: model-review README documents unexported APIs

- Status:
  holds;
  `package/pi-shared/model-review/README.md:25` and `:54` still name `runStructuredReviewAttempt()`,
  `runReviewWithFallback()`,
  and `StructuredReviewContract`,
  which no TypeScript source exports.
- Met:
  reader's observation (search).
- Loss:
  wrong result a user meets,
  because the documented entry points cannot be called.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1511: scope-patterns documents mutation it does not perform

- Status:
  holds;
  `package/agent-harness-shared/model-selection/src/scope-patterns.ts:208` still says `same accumulator`,
  while `:222` builds a fresh array and `:69` clears and re-pushes the accumulator.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  because a caller trusting the contract gets no append.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1523: import-attributes README uses bold-label bullets

- Status:
  holds;
  `package/rolldown-plugin/import-attributes/README.md` still has bold-label bullets at lines 44,
  51,
  and 56.
- Met:
  reader's observation.
- Loss:
  time,
  because structure renders as emphasis.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same MD6 shape as 1585,
  1686, 1702.

### 1526: null-deref TSDoc quotes V8 message

- Status:
  no longer holds;
  `package/runtime-error/bun/src/null-deref.ts` now quotes Bun's `null is not an object (evaluating 'value.property')` wording and names Bun 1.4.4 (commit `6fc5822ccf`).
- Met:
  real run;
  the issue probe ran Bun and got its actual message.
- Loss:
  nothing now;
  while open handlers matched the wrong string.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1527: oom fixture TSDoc glued to chunks

- Status:
  holds;
  `package/runtime-error/bun/src/oom.ts` still attaches the fixture-purpose TSDoc to `const chunks` after the import,
  with no file-level purpose comment.
- Met:
  reader's observation.
- Loss:
  time,
  from misleading declaration documentation.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1529: unhandled-rejection keeps event loop alive needlessly

- Status:
  holds;
  `package/runtime-error/bun/src/unhandled-rejection.ts` still carries `KEEP_ALIVE_MS` and `await wait(...)`,
  and `package.json` still declares `@monochromatic-dev/async-time-core`.
- Met:
  real run;
  the issue probe ran Bun and saw the rejection without the keep-alive.
- Loss:
  time and an unused dependency surface.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1533: shim READMEs name missing troubleshooting file

- Status:
  holds;
  the four shim READMEs under `package/pnpm-override/shim-*` and four lines in `doc/dependency-blocklist.md` still name `TROUBLESHOOTING.dependencies.md`.
- Met:
  reader's observation (path check).
- Loss:
  wrong result a user meets,
  because the audit-trail pointer leads nowhere.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1534: proper-lockfile shim anchors stale pi version

- Status:
  holds;
  `package/pnpm-override/shim-proper-lockfile/README.md` names pi-coding-agent 1.5.2 and keeps anchors such as `dist/main.js:377` and `model-registry.js:519`,
  while the lock resolves 1.10.0.
- Met:
  reader's observation (probe read the installed dist).
- Loss:
  wrong result a user meets,
  because every re-verification anchor is wrong.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same anchor defect as 1697.

### 1537: readable-stream shim declaration not constructable

- Status:
  holds;
  `package/pnpm-override/shim-readable-stream/index.d.cts` still declares `export = Stream` as the `node:stream` module namespace while the runtime export is the constructable `Readable`.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  because the documented `new Readable(...)` form fails TypeScript.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1545: TSDoc mutates tags claim absent effects

- Status:
  holds;
  the three `@mutates` tags remain in `package/ssg/aquati.cat/src/build/fingerprint-naming.ts:19`,
  `src/client/index.ts:49`,
  and `src/lib/cache.ts:177`.
- Met:
  reader's observation.
- Loss:
  work,
  because false contracts corrupt ownership proofs.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1550: resolveWorkerCount docs and override disagree

- Status:
  holds;
  `package/ssg/aquati.cat/src/build/compress-lib.ts` still documents both paths capped by availableParallelism while the override branch caps only by fileCount.
- Met:
  plan waiting on an owner decision;
  the triage comment asks whether the escape hatch stays uncapped.
- Loss:
  wrong result a user meets,
  through a contract mismatch and possible worker oversubscription.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1554: docs describe reverse git log not run

- Status:
  no longer holds;
  `package/ssg/aquati.cat/README.md` now documents `git log --follow --diff-filter=AM` and `getPostDates` mentions `--reverse` only as the avoided alternative.
- Met:
  reader's observation.
- Loss:
  nothing now;
  while open readers debugged with a command the build never ran.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1559: quiz prose uses em-dashes

- Status:
  holds;
  `package/ssg/aquati.cat/src/content/en/guess-the-tagline.mdx` still has em-dashes at lines 88,
  105,
  178,
  and 340.
- Met:
  reader's observation.
- Loss:
  time,
  through prose style drift.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same WR2 rule as 1703.

### 1575: fixture generator line count off by one

- Status:
  no longer holds;
  `package/test-fixture/file-enforcer-perf` was retired in commit `60ff5e26d5`.
- Met:
  reader's observation.
- Loss:
  nothing now;
  while open generated docs had 101 lines against a 100-line claim.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1576: TODO hard wrap splits perf.config.ts

- Status:
  no longer holds;
  `package/test-fixture/file-enforcer-perf/TODO.md` was removed with its package in commit `60ff5e26d5`.
- Met:
  reader's observation.
- Loss:
  nothing now;
  while open the rendered bullet named a nonexistent `config.ts`.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1579: data-sequence exports map has no package entry

- Status:
  holds;
  `package/test-fixture/data-sequence/package.json` still exports only `"./*": "./src/*"`,
  so the documented bare imports still fail.
- Met:
  real run;
  the issue probe and its failing test resolved the bare name and got ERR_PACKAGE_PATH_NOT_EXPORTED.
- Loss:
  wrong result a user meets,
  because every documented bare import fails.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same package export surface as 1580.

### 1580: data-sequence README lists factories not in barrel

- Status:
  holds;
  `package/test-fixture/data-sequence/README.md:28` and `:30` list `generateConsecutiveArray` and `generateProgressivePromises`,
  while `src/index.ts` re-exports only array,
  generator,
  and promises modules.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  because the documented factories are unreachable from the barrel.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same package export surface as 1579.

### 1582: array0to999 example uses undeclared i

- Status:
  holds;
  `package/test-fixture/data-sequence/src/array.0to999.ts:63` still slices with `i` while the loop variable is `loopIndex`.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  because the copied example throws ReferenceError.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none;
  same file has the separate truthiness defect 1583.

### 1583: array0to999 truthiness comment inverted

- Status:
  holds;
  `package/test-fixture/data-sequence/src/array.0to999.ts:44` still says subtracting 999 makes only 999 truthy,
  though it makes 999 falsy.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  because a reader writes the inverse predicate.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none;
  same file has the separate example defect 1582.

### 1585: data-sequence README uses bold-label bullets

- Status:
  holds;
  `package/test-fixture/data-sequence/README.md` still has bold-label bullets at lines 9,
  11,
  28,
  and 30.
- Met:
  reader's observation.
- Loss:
  time,
  because API structure renders as emphasis.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same MD6 shape as 1523,
  1686, 1702.

### 1598: typeface README splits opentype.js

- Status:
  holds;
  `package/typeface/aquaticat/README.md` still ends a line with `opentype.` and starts the next with `js`.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  because the rendered identifier is broken.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1609: cargo-publish job family copied per crate

- Status:
  holds in part;
  the detect job is now one job,
  but publish,
  build,
  and release jobs are still copied per crate across `.github/workflows/cargo-publish.yml`.
- Met:
  reader's observation.
- Loss:
  work,
  because edits and guards still must be repeated per crate.
- Overtaken:
  no;
  the chromapm replacement added crate jobs rather than ending the copies.
- Duplicate:
  none.

### 1611: COPILOT_REVIEW example commands wrapped

- Status:
  holds;
  `.github/COPILOT_REVIEW.md:42` still splits `git push origin main:` from `stub-copilot-review`,
  and the `gh pr create` title still wraps.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  because copied commands fail.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none;
  same file has the separate heading defect 1614.

### 1614: COPILOT_REVIEW labels and title em-dash

- Status:
  holds;
  `.github/COPILOT_REVIEW.md:1` still has an em-dash and the section labels are still plain paragraphs.
- Met:
  reader's observation.
- Loss:
  time,
  because the document has no outline.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none;
  same file has the separate command-wrap defect 1611.

### 1618: inference-canary paths still use packages tree

- Status:
  holds;
  `package-paused/dev-script/inference-canary/src/codegen/system-prompt.ts:58` still reads `packages/config/oxlint/src`,
  and the other stale `packages/` references remain.
- Met:
  reader's observation (probe readdir got ENOENT).
- Loss:
  wrong result a user meets,
  because the entry point fails at import.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same stale-path class as 1494, 1626.

### 1619: inference-canary-viewer names missing Dockerfile.canary

- Status:
  holds;
  `package-paused/dev-script/inference-canary-viewer/docker-compose.yml:24` still names `Dockerfile.canary`,
  which is absent.
- Met:
  plan waiting on an owner decision;
  triage asks whether to revive or retire the stack.
- Loss:
  wrong result a user meets,
  because the documented compose build cannot start.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1620: isWithinRoot rejects nested Windows paths

- Status:
  holds;
  `package-paused/desktop-daemon/editord/src/server/operations/assert-within-root.ts:34` still appends `/` and compares with `startsWith`.
- Met:
  reader's observation (simulated with `path.win32`).
- Loss:
  wrong result a user meets,
  because the Windows editor cannot open or save files.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1623: editord, inference-canary, module-es classic loops

- Status:
  holds;
  classic `for (let` loops remain,
  for example at `package-paused/desktop-daemon/editord/src/client/completion/render.ts:78` and `indent.ts` twice.
- Met:
  reader's observation (search).
- Loss:
  time,
  through style drift.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same rule in other trees:
  1487, 1625.

### 1624: module/es inQuotes comment uses em-dash

- Status:
  holds;
  the suppression comment in the three `hasQuotedSyntax` modules under `package-paused/module/es` still contains an em-dash at line 32.
- Met:
  reader's observation.
- Loss:
  time,
  through style rule violation.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1625: webapp-forge, web-demo, module-es classic loops

- Status:
  holds;
  classic `for (let` loops remain across those paused trees,
  for example `package-paused/webapp-forge/seed/src/content.ts:67`.
- Met:
  reader's observation (search).
- Loss:
  time,
  through style drift.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same rule in other trees:
  1487, 1623.

### 1626: paused and deprecated trees keep packages paths

- Status:
  holds;
  paths such as `package-paused/webapp-forge/stress/garage.Dockerfile:14` and `package-deprecated/mcp/nvim/package.json:35` still use pre-rename `packages` spellings.
- Met:
  reader's observation (search).
- Loss:
  wrong result a user meets,
  because documented build paths and commands point at missing files.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same stale-path class as 1494, 1618.

### 1627: CSS uses !important at ten sites

- Status:
  holds;
  ten `!important` declarations remain across the paused stylesheet,
  exa-search CSS,
  and deprecated audit HTML.
- Met:
  plan waiting on an owner decision;
  triage asks whether the shiki overrides get an exemption or a rewrite.
- Loss:
  time,
  through cascade maintenance.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1628: messages-demo var() fallback color

- Status:
  holds;
  `package-paused/webapp-content/messages-demo/src/client/styles.css:251` still uses `var(--color-bg, #fff)`.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  because a missing token is hidden by a hardcoded color.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1632: stress README uses markdown table

- Status:
  holds;
  `package-paused/webapp-forge/stress/README.md:11` still contains the pipe table.
- Met:
  reader's observation.
- Loss:
  time,
  through doc style.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1633: glass styles.ts hardcodes styling

- Status:
  holds;
  `package-paused/web-demo/glass/src/styles.ts` still has the cited `font`,
  `top`,
  `text-align`,
  and `border` lines with raw colors and px values.
- Met:
  reader's observation.
- Loss:
  work,
  because the paused demo remains a template for the banned shape.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1634: mcp-nvim and paper2vn raw console tags

- Status:
  holds;
  `package-deprecated/mcp/nvim/src` and `package-paused/webapp-edu/paper2vn/src/build.ts` still log through raw console with `[mcp-nvim]` and `[paper2vn]` prefixes.
- Met:
  reader's observation (search).
- Loss:
  work,
  through duplicated unstructured logging.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1635: mcp-nvim README says LSP only

- Status:
  holds;
  `package-deprecated/mcp/nvim/README.md:24` still claims LSP diagnostics only while `src/index.ts:24` describes merged LSP and oxlint results.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  through misattributed diagnostics.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1636: nvim-lua comment points above, wrongly

- Status:
  holds;
  `package-deprecated/mcp/nvim/src/nvim-lua.ts:32` still says types are guaranteed by `the Lua code above`.
- Met:
  reader's observation.
- Loss:
  time,
  from a wrong positional comment.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1640: root configs use pre-rename packages paths

- Status:
  no longer holds;
  commit `fba662ba15` changed the KWin negations to `/package/kwin/...` and the Caddyfile to `package-paused/`.
- Met:
  reader's observation.
- Loss:
  nothing now;
  while open KWin files could drop from the index and Caddy instructions named a missing root path.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same stale-path class as 1626.

### 1642: root config comments cite docs family

- Status:
  holds;
  `.pnpmfile.mjs:20`,
  `.pnpmfile.policies.json:2` and `:58`,
  and `.gitignore:7` still cite `docs/` paths while the repo keeps `doc/`.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  because the dependency policy pointer dangles.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1643: docker-compose runs missing ai-proxy task

- Status:
  no longer holds;
  commit `764030330e` deleted the root `docker-compose.yml` and its ai-proxy service.
- Met:
  plan waiting on an owner decision;
  triage had asked what the proxy should run.
- Loss:
  nothing now;
  while open the container exited at startup.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1645: file-enforcer ignores MIT license text

- Status:
  holds;
  `file-enforcer.config.jsonc` still maps only CC-BY-SA-4.0,
  GPL-3.0-or-later,
  and LGPL-3.0-or-later,
  and the eight AND-MIT forks under `package/upstream-fork/` still carry hand copies of `LICENSES/MIT.txt`.
- Met:
  reader's observation.
- Loss:
  work,
  because MIT copies can drift and a new AND-MIT package lacks the text.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1649: root Dockerfiles pipe unpinned installers

- Status:
  holds for the surviving site;
  the root Dockerfile is gone and playwright.Dockerfile is pinned,
  but `package/vm-builder/cli/Containerfile:89` still pipes `mise.jdx.dev/install.sh` into `sh`.
- Met:
  reader's observation.
- Loss:
  work,
  through supply-chain exposure and non-reproducible images.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1650: node.config.json grants all and loads nowhere

- Status:
  holds;
  `node.config.json` still sets `permission: true` with `allow-fs-read` and `allow-fs-write` equal to `*`,
  and no repository path loads it.
- Met:
  plan waiting on an owner decision;
  triage asks whether to harden with it or delete it.
- Loss:
  time,
  from a misleading security posture.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1651: tests reach own source instead of artifact

- Status:
  holds;
  the oxlint rule remains at error and 2,624 unit test imports still reach relative `.ts` source files,
  for example `package/deps-update/cli/src/report.unit.test.ts:13`.
- Met:
  real run;
  the issue probe ran the lint task and got three rule errors.
- Loss:
  wrong result a user meets,
  because tests prove nothing about shipped output.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none;
  related import rule 1652.

### 1652: cross-package imports reach built artifacts

- Status:
  holds;
  bare root specifiers still resolve to built output,
  for example `package/file-manager/variant-electron/src/main.ts:27` imports `@monochromatic-dev/logger-core` rather than `/ts`.
- Met:
  reader's observation (search).
- Loss:
  work,
  because buildless consumption and test order break.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none;
  related import rule 1651.

### 1653: published packages keep the ts subpath

- Status:
  holds;
  68 published manifests export `./ts` or `./ts/*`,
  and 64 lack `publishConfig.exports`,
  so they ship source.
- Met:
  reader's observation (manifest scan).
- Loss:
  wrong result a user meets,
  because external consumers can deep-import untested source.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1654: trailing export blocks contradict TQ2

- Status:
  holds;
  trailing `export { }` blocks remain,
  for example `package/agent-harness-shared/current-time-context/src/index.ts:75` and `package/pi-plugin/goal/src/effects.ts:132`.
- Met:
  plan waiting on an owner decision;
  triage asks to enforce TQ2 or amend it.
- Loss:
  work,
  because two authorities disagree across many files.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1655: imports skip blank-line grouping

- Status:
  holds;
  `package/search-fetch/core/src/config.ts:7` and `:8` still run a builtin import into a workspace import with no group break,
  and the review skill still flags ungrouped imports.
- Met:
  plan waiting on an owner decision;
  triage asks to add a rule or drop the standard.
- Loss:
  time,
  through an unenforced style split.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1656: workspace source-import doc claims every package exports ts

- Status:
  holds;
  `doc/decision/workspace-ts-source-imports.md:13` still says every package exports `"./ts"`,
  while `package/config/rolldown/package.json` exports `./.ts`,
  `./.node.ts`,
  and `./.client.ts` and the claude-code-plugin source package uses other subpaths.
- Met:
  reader's observation.
- Loss:
  time,
  because readers and scans misjudge ST3 compliance.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1658: test:unit tasks run without build dependency

- Status:
  holds in part;
  140 packages have unit tests importing their own dist,
  and 102 of them still run a `test:unit` task with no build dependency.
- Met:
  reader's observation (manifest and test scan).
- Loss:
  wrong result a user meets,
  because tests validate stale or absent dist.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none;
  related depends-rule issue 1660.

### 1659: no-restricted-syntax suppressions lack LN3 doc

- Status:
  holds;
  over 300 files still carry `no-restricted-syntax` suppressions and no LN3-shaped doc covers the rule family.
- Met:
  reader's observation (search).
- Loss:
  work,
  because inline justifications can rot without the required record.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1660: root convention bans depends while tasks use it

- Status:
  holds;
  `mise.toml:649` still says `never use depends or post depends`,
  while package mise files declare 304 `depends` sites.
- Met:
  reader's observation (search).
- Loss:
  time,
  because the written rule and task graph disagree.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none;
  related test-guard issue 1658.

### 1662: root camelCase task names

- Status:
  holds in part;
  `testDockerImage` is gone,
  but `buildAndTest`,
  `watch:buildAndTest`,
  `prepareAndBuild`,
  and `prepareAndBuild--allowFailure` remain camelCase in `mise.toml`.
- Met:
  plan waiting on an owner decision;
  the issue comment lays out rename and document options.
- Loss:
  time,
  through naming inconsistency across docs and tasks.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1663: packages import undeclared modules

- Status:
  holds;
  `package/oxlint-plugin/stylistic/package.json` still declares no `oxlint`,
  and `package/dom/core/package.json` still declares no `@playwright/test`,
  among other undeclared imports.
- Met:
  reader's observation.
- Loss:
  work,
  because standalone or root-less consumption breaks.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1664: packages declare unreferenced dependencies

- Status:
  holds in part;
  auto-mode entries are gone,
  but `package/mutation-test/cli/package.json` still declares `@optique/core` and `@optique/run` and `package/oxlint-plugin/test-import/package.json` still declares `type-fest`,
  with no import sites.
- Met:
  reader's observation (manifest and source scan).
- Loss:
  time,
  through misleading dependency graph and install surface.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1667: catalog keeps entries with no active consumer

- Status:
  holds;
  24 default-catalog entries in `pnpm-workspace.yaml` have no active workspace consumer,
  such as `@libsql/client` and `happy-rusty`.
- Met:
  plan waiting on an owner decision;
  the comment says paused-tree treatment is the owner's call.
- Loss:
  time,
  because stale catalog ranges hide which versions are live.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1668: error name idiom repeats with no owner

- Status:
  holds;
  `this.name = '...'` still repeats across package sources,
  now 476 matching assignments under `package/`,
  and no NamedError owner exists.
- Met:
  reader's observation (search).
- Loss:
  work,
  because a typo or rename leaves `error.name` stale.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1669: absence unique symbol sentinels repeat

- Status:
  holds;
  79 absence-named `unique symbol` declarations remain across `package/`,
  still with mixed spellings.
- Met:
  reader's observation (search).
- Loss:
  work,
  because the inferred spelling can widen and no single absent contract exists.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1670: isErrnoException guards repeat

- Status:
  holds;
  seven `function isErrnoException` definitions remain,
  including `package/config/tofu/src/resolve_hosts.ts:211`,
  `package/git-executable/core/src/resolve-real-git.ts:267`,
  and `package/wg/cli-quicker/src/errors.ts:586`.
- Met:
  reader's observation (search).
- Loss:
  wrong result a user meets,
  because the same value passes the guard differently by module.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1671: isRecord guards repeat

- Status:
  holds;
  104 `function` or `const` `isRecord` declarations remain across `package/`.
- Met:
  reader's observation (search).
- Loss:
  work,
  because narrowed types split and copies keep spreading.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1673: character predicates redeclared

- Status:
  holds;
  single-character predicates still repeat across packages,
  for example `package/monorepo-task/core-exec/src/oxlint-augment.ts:75` and `:113` and several subagent-driver files.
- Met:
  reader's observation (search).
- Loss:
  work,
  because any correction to the shared owner misses the copies.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1675: sync/async twin bodies lack arrangement

- Status:
  holds;
  `package/pipe/core/src/run.ts:33` and `:180` still hand-write `runPipe` and `runPipeAsync`,
  and `package/or-throw/core/src/satisfies-or-throw.ts` still holds its twin pairs,
  with no arrangement statement.
- Met:
  reader's observation.
- Loss:
  work,
  because fixes can drift by omission.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1676: plural directory segments survive under package

- Status:
  holds;
  all seven listed plural directories still exist under `package/`,
  including `package/ide/app/design/questions` and `package/learning/rust/lessons`.
- Met:
  reader's observation.
- Loss:
  time,
  because the directory invariant scan stays noisy.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1681: project-code-review skill names wrong helpers

- Status:
  holds;
  `.agents/skills/project-code-review/SKILL.md` still uses `notNullishOrThrow`,
  `module-es`,
  `outdent`,
  and `@cspotcode/outdent` at the cited lines.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  because agents following the skill emit unresolvable imports.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1683: audit write-ups cite missing paths

- Status:
  holds;
  `doc/audit/2026-05-14-repo-assessment.md:170` and `doc/audit/dry.md:1366` still cite paths that do not resolve,
  without in-place move notes.
- Met:
  reader's observation (path sweep).
- Loss:
  wrong result a user meets,
  because citations send readers to missing files.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same stale-doc-path class as 1712.

### 1684: audit README is a dependency report

- Status:
  holds;
  `doc/audit/README.md:1` is now `# Dependency security report` but is still the report,
  not the audit family index,
  and no `doc/audit/dependency-security.md` exists.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  because the family entry point is not an index.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1685: audit bold spans wrapped across lines

- Status:
  holds;
  wrapped `**` lines remain in `doc/audit/README.md`,
  `zstd-vet-2026-06-17.md`,
  `bench-compile-vs-match.md`,
  and the resharp bug file.
- Met:
  reader's observation (search).
- Loss:
  wrong result a user meets,
  because rendered pages show literal asterisk pairs.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same MD8 defect as 1700.

### 1686: audit bold-label bullets and bold lines

- Status:
  holds;
  `doc/audit` still has 394 bold-label bullets and one standalone bold line.
- Met:
  reader's observation (search).
- Loss:
  time,
  because pseudo-headings stay outside the outline.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same MD6 shape as 1523,
  1585, 1702.

### 1689: consistency tallies contradict themselves

- Status:
  holds;
  `doc/audit/consistency.md:118` still says 15 packages lack `version` while `:135` lists `missing (13)`,
  and the sideEffects buckets still do not sum to 69.
- Met:
  reader's observation (arithmetic).
- Loss:
  wrong result a user meets,
  because remediation lists rest on unreliable counts.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1690: audit prose points by relative position

- Status:
  holds;
  nine positional phrases remain in `doc/audit`,
  for example `doc/audit/dry.md:545` `see fork finding above`.
- Met:
  reader's observation (search).
- Loss:
  time,
  because references break on reorder.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same WR5 rule as 1701.

### 1691: audit dry.md blesses exitCode idiom

- Status:
  holds;
  `doc/audit/dry.md:1362` still calls the `process.exitCode = 1` catch-block idiom conforming and tells later audits not to re-flag it.
- Met:
  reader's observation.
- Loss:
  work,
  because a standards violation stays blessed and spreads.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1692: audit HTML tables lack exemption note

- Status:
  holds;
  `doc/audit/let.md`,
  `em-dash.md`,
  and `arm64-bug-01-unicode-property-compile-blowup.md` still contain `<table>` without the documented exemption note.
- Met:
  reader's observation (search).
- Loss:
  time,
  because exemption and violation cannot be told apart.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same MD5 shape as 1699.

### 1693: sticky-flow page hardcodes dark palette

- Status:
  no longer holds;
  `doc/audit/file-manager-sticky-flow.html` now declares `color-scheme: light dark` and a `prefers-color-scheme: light` token set (commit `493ebbaf2c`).
- Met:
  reader's observation.
- Loss:
  nothing now;
  while open a light-scheme viewer got an unreadable page.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1696: readable-stream decision doc cites gone packages

- Status:
  holds;
  `doc/decision/readable-stream-shim.md` still presents winston and isomorphic-git consumers as current and names `//package/mcp/nvim` and `//package/webapp-forge` tasks that do not resolve.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  because the verification plan cannot be re-run.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1697: proper-lockfile decision doc anchors stale version

- Status:
  holds;
  `doc/decision/proper-lockfile-removal.md:6` and `:49` still name pi-coding-agent 0.74.0,
  with `dist/main.js:377` and `model-registry.js:519` anchors that do not match the resolved package.
- Met:
  reader's observation (probe of installed dist).
- Loss:
  wrong result a user meets,
  because re-verification anchors find nothing.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same anchor defect as 1534.

### 1699: HTML tables outside exemption violate MD5

- Status:
  holds;
  `doc/decision/font-subsetting.md` and `doc/decision/pi-context-management.md` still contain `<table>` without an exemption note.
- Met:
  reader's observation (search).
- Loss:
  time,
  through table rule drift.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same MD5 shape as 1692.

### 1700: lone closing emphasis lines render literally

- Status:
  holds;
  nine lone `**` lines remain in `doc/decision`,
  including `proper-lockfile-removal.md:304` and `readable-stream-shim.md:505`.
- Met:
  reader's observation (search).
- Loss:
  wrong result a user meets,
  because rendered pages show literal asterisks.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same MD8 defect as 1685.

### 1701: decision prose points by relative position

- Status:
  holds;
  six pointer phrases remain in `doc/decision`,
  for example `aube-vs-pnpm-no-aube.md:163` and `deps-cube.md:371`.
- Met:
  reader's observation (search).
- Loss:
  time,
  because references break on reorder.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same WR5 rule as 1690.

### 1702: doc trees use bold labels for headings

- Status:
  holds;
  the doc trees still carry 336 bold-label bullets and 45 standalone bold lines.
- Met:
  reader's observation (search).
- Loss:
  time,
  because pseudo-headings stay outside outlines.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same MD6 shape as 1523,
  1585, 1686.

### 1703: doc trees use em-dashes and double hyphens

- Status:
  holds;
  51 em-dash lines and 141 double-hyphen separator lines remain in the decision,
  philosophy,
  limitation,
  migration,
  and misc trees.
- Met:
  reader's observation (search).
- Loss:
  time,
  through prose style drift.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same WR2 rule as 1559.

### 1704: doc trees use italic emphasis

- Status:
  holds;
  italic emphasis remains,
  for example `doc/decision/prefer-readonly-result-provenance.md:53` and `:54`.
- Met:
  reader's observation (search).
- Loss:
  time,
  through emphasis inconsistency.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1705: numbered markers use mixed padding

- Status:
  holds;
  the same doc trees still mix padded and unpadded numbered markers,
  83 padded against 395 unpadded.
- Met:
  reader's observation (search).
- Loss:
  time,
  through list alignment drift.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1706: three doc headings break MD6 hygiene

- Status:
  holds in part;
  the portability title is now sentence case,
  but `doc/decision/prefer-readonly-result-provenance.md:1287` and `doc/decision/slint-ide-0x-scope.md:476` still lack a blank line before the heading.
- Met:
  reader's observation.
- Loss:
  time,
  through heading rendering and outline hygiene.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  none.

### 1712: docs still act on package/module/es after move

- Status:
  holds in part;
  `doc/agent/regression-suite.md:110` now uses `package-paused/module/es/src` with a move note,
  but `doc/todo/build-system.md:68` and `:71` still cite the moved path and unrunnable command.
- Met:
  reader's observation.
- Loss:
  wrong result a user meets,
  because the living doc and scored prompt name a path and command that do not resolve.
- Overtaken:
  no,
  none of the three later changes.
- Duplicate:
  same stale-doc-path class as 1683.
