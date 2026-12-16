# Open issues outside the review, part 01 of 12, read against the tree on 2026-12-15

This file is a reading of 95 open issues that the whole-repository review of 2026-10-31 did not file,
part 01 of 12 of the owner's backlog sort started on 2026-12-15.
Unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
Each issue was read with `gh issue view` and its named paths and symbols were checked at `origin/main`;
no build and no test suite ran.
Nothing in the repository was changed and nothing was posted to GitHub.
The later changes checked in each entry are the split of the Git wrapper's crate
(finished 2026-12-10),
the move of the checkout to ZFS on 2026-12-13,
and chromapm replacing mpm-shadow on 2026-12-14.

## Counts

- `holds`:
  74
- `no longer holds`:
  17
- `cannot tell`:
  4
- Total read:
  95
- Overtaken by one of the three later changes:
  1 (issue 149)

## 15: dev branch and branch protection

`holds`,
on the owner's own note rather than a run.
GitHub has no `dev` branch (`gh api repos/Aquaticats/Monochromatic/branches/dev` answers 404),
and `main` protection requires signatures but no pull request review.
Lost while it stays:
nothing a user meets,
an open branching preference.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 32: webapp-forge server README pointer

`holds` in the paused tree.
`package-paused/webapp-forge/server/README.md:23` still points at
`~/.claude/plans/let-s-put-our-effort-valiant-hopper.md`;
the package was paused on 2026-05-25 in `e26035dbb2`.
Met by:
a reader's observation (the audit),
not a run.
Lost while it stays:
nothing a user meets,
the package is out of the active workspace.
Overtaken by the three later changes:
no.
Another issue in this part: 33.

## 33: messages-demo README pointer

`holds` in the paused tree.
`package-paused/webapp-content/messages-demo/README.md:21` still points at
`~/.claude/plans/build-a-demo-of-composed-quill.md`;
the package moved to the paused tree on 2026-06-19 in `3da4489d3d`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part: 32.

## 37: missing package manifests

`holds` in part.
`package/claude-code-plugin/statusline` and `package/intellij-plugin/islands-black` now have
`package.json` and `mise.toml`;
`package/claude-code-plugin/research-agent` still has only `README.md`,
`TROUBLESHOOTING.md`,
`agents/` and `.claude-plugin/`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets,
the workspace only misses a member.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 38: missing config mise.toml

`holds` in part.
`package/config/tofu/mise.toml` exists now;
`package/config/cosign` and `package/config/dotfiles` still have no `mise.toml`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 41: LINE_HEIGHT disagreement

`holds`.
`package/ssg/aquati.cat/src/style/constants.ts:18` holds `LINE_HEIGHT = 1.6`;
`package/done/app/src/client/component/top-nav-styles.ts:52` holds `LINE_HEIGHT = 1 / 2`;
the two `editord` sites live in `package-paused/desktop-daemon/editord`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets,
a drift risk.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 42: duplicate DEFAULT_DATABASE_PATH in the forge server

`holds` in the paused tree.
`package-paused/webapp-forge/server/src/lib/auth.ts` and `src/data/db.ts` still each declare it.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets,
the package is paused.
Overtaken by the three later changes:
no.
Another issue in this part: 77.

## 44: shared terminal-title module

`no longer holds`.
`package/agent-harness-shared/terminal-title/src/index.ts` exports `buildToolTitle` and `buildTerminalTitle`;
`package/pi-plugin/terminal-title` and
`package/claude-code-plugin/source/src/handler/terminal-title/index.ts` import it;
`formatter-utils.ts` is gone from both consumers.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 45: shared single-page-app build helper

`holds`.
`package/doodle-widget/app/src/build.ts` and `package/syllable-break-demo/app/src/build.ts` exist,
beside paused `paper2vn` and `inference-canary-viewer`;
no shared `buildSinglePageApp` helper exists.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 46: generated plugin entry shells

`holds`.
Ten `package/claude-code-plugin/*/src/index.ts` shells exist,
and `file-enforcer.config.jsonc` has no rule that generates them.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 47: shared webapp helpers

`holds`.
Copies remain in both active and paused packages:
`isRecord` in four `package/config/tofu/src` files and `package/crate-release/cli/src/json-value.ts:42`,
`getArgumentValue` in `package/done/app/src/lib/args.ts:29`,
`requireParam` in `package/done/app/src/server-api-routes.ts:44`;
`package-paused/module/es` is paused.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 48: shared Mulberry32 PRNG

`holds` in the paused tree.
`package-paused/webapp-content/messages-demo/src/lib/seed.ts:211` and
`package-paused/webapp-forge/seed/src/rng.ts:27` hold the constant;
no `module/rng` package exists,
and both consumers are paused.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing active.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 49: shared HIGHLIGHT_GROUPS

`holds`.
`HIGHLIGHT_GROUPS` survives in `package/ssg/aquati.cat/src/client/highlight-groups.ts` and `client/tags.ts`,
and in paused `editord` and `inference-canary-viewer`;
no shared package exists.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 50: shared numeric constants

`holds`.
`package/const/core/src` now holds `byte.ts`,
`time.ts`,
`fraction.ts` and `http-status.ts`,
but copies remain:
`MS_PER_SECOND` in 18 files,
`HALF` in 11,
`DECIMAL_RADIX` in 6.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
88 for the HTTP status codes.

## 52: shared JSON-RPC types

`holds`.
`JsonRpcRequest` is declared in `package/mcp/stdio/src/json-rpc.ts` and
`package-paused/desktop-daemon/editord/src/server/lsp/json-rpc-encode.ts`;
no shared JSON-RPC package exists.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 53: DEFAULT_PORT values and a port registry

`holds`.
`DEFAULT_PORT = 3_000` in `package/done/app/src/server.ts:68` and `package/done/variant-postcss/src/server.ts:65`;
`package/rss/app/src/port.ts` holds `4_112`;
no port registry document was found under `doc/`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing unless both servers run together (port collision).
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 57: adopt fallow as an audit tool

`holds`.
`doc/audit/fallow-tools.md` exists;
no `.fallowrc.json`,
no fallow baseline and no fallow task in `mise.toml`.
Met by:
a real run on the prototype branch produced 744 findings per the audit.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 58: README heading convention

`holds`.
Headings still vary:
`# RSS Reader` in `package/rss/app/README.md`,
`# Done`,
`# aquati.cat`,
`# @monochromatic-dev/figma-kiwi`,
`# tofu - Hetzner Cloud firewall manager`;
`AGENTS.md` records no convention.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 59: standardize package.json fields

`holds`.
No package conventions document exists under `doc/`;
fields still differ,
for example `package/async-iter/core/package.json` has no `sideEffects` and carries version `0.0.1`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
126 for `sideEffects`.

## 60: license model document

`holds`.
No document under `doc/` explains the license split;
per-package `LICENSES/` folders exist now but no policy names which package takes which license.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 62: empty css fixture mise.toml files

`holds`.
All four `package/test-fixture/css-*/mise.toml` files declare no tasks (only comments);
sibling `package/test-fixture/data-sequence/mise.toml` defines tasks.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 63: singular and plural mismatch in the rolldown plugin

`no longer holds`.
The directory is `package/rolldown-plugin/import-attributes` and the name is
`@monochromatic-dev/rolldown-plugin-import-attributes`,
both singular;
the old plural path was removed on 2026-07-15 in `68c717e036`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 64: one which() in terminal-exec

`no longer holds`.
`package/terminal-exec/cli/src/which.ts:99` declares the single `which`;
`validate.ts:71` and `windows.ts:54` call it.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 65: shared validateName between mvm and vmsync

`holds`.
`validateName` is still declared in `package/mvm/cli/src/config.ts:257` and `package/vmsync/cli/src/config.ts:172`;
no shared VM package exists.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 67: shared format helpers

`holds` in part.
`formatBytes` is now in `package/numeric-format/core/src/byte.ts:40` and
`package/mvm/cli/src/download-progress.ts` imports it;
`formatMs`,
`formatNumber`,
`formatRelative` and a shared `parseMemoryToBytes` are absent
(only `package/vmsync/cli/src/boot.ts:368` has `parseMemoryToBytes`).
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 69: consolidate the done fork

`holds`.
`package/done/app` and `package/done/variant-postcss` still each declare `BlockerSummary` three times
and `RenderResult`;
no `done-shared` package exists.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part: 83.

## 70: shared SQLite bootstrap

`holds`.
`package/done/app/src/lib/db.ts` and `package/done/variant-postcss/src/lib/db.ts`
still carry their own path and migration helpers;
no shared bootstrap package exists.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part: 77.

## 71: shared CSS module declaration

`holds`.
Identical `src/env.d.ts` files declaring `module '*.css'` live in `package/done/app`,
`package/done/variant-postcss` and `package/rss/app`;
`package/config/typescript` exports no `env` types entry.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 72: shared jsx-to-html

`holds`.
`package/ssg/aquati.cat/src/lib/jsx-to-html.ts` and
`package-paused/webapp-forge/server/src/fragments/jsx-runtime.ts` both exist;
no shared module exists.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing active.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 73: shared QuestionGroup component

`holds`.
`package/ssg/aquati.cat/src/component/question-radio.ts` and `question-checkbox.ts` are both 537 lines;
no `QuestionGroup` exists.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 74: webapp-forge stress shared constants

`holds` in the paused tree.
`package-paused/webapp-forge/stress/src/scenarios` still duplicates the constants and `readConfig`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing active.
Overtaken by the three later changes:
no.
Another issue in this part: 81.

## 75: paper2vn screen interface

`holds` in the paused tree.
`package-paused/webapp-edu/paper2vn/src/client/screens/*.ts` still exports six `mount` functions.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing active.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 76: shared client build config helper

`no longer holds`.
tsdown is gone;
each active webapp's `rolldown.client.config.ts`
(for example `package/done/app/rolldown.client.config.ts` and `package/ssg/aquati.cat/rolldown.client.config.ts`)
is a short `clientConfig({ input })` call over `@monochromatic-dev/config-rolldown/.client.ts`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 77: DEFAULT_DATABASE_PATH collisions

`holds`.
`package/done/app/src/lib/db.ts:27` and `package/done/variant-postcss/src/lib/db.ts:27`
both default to `./data/done.db`;
the paused forge server still declares its constant twice.
Met by:
a reader's observation,
not a run.
Lost while it stays:
two apps run from one cwd can overwrite one database file (a wrong result).
Overtaken by the three later changes:
no.
Another issue in this part:
42, 70.

## 78: DEBOUNCE_MS and VERTICAL_OFFSET values

`holds`.
`DEBOUNCE_MS` is 200 in `package/ssg/aquati.cat/src/client/search.ts:84` and 150 in paused `editord`;
`VERTICAL_OFFSET` is 4 and 8 across paused `editord` popups.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 79: done-postcss intra-package constants

`holds`.
`FULL_PERCENT = 100` is declared ten times in `package/done/app/src/client`;
`TOUCH_TARGET = 3` in `package/done/app/src/client/mixins.ts:25` and
`package/ssg/aquati.cat/src/style/constants.ts:38`.
The named `done-postcss` package no longer declares them.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 80: messages-demo PREVIEW_MAX_LENGTH

`holds` in the paused tree.
`PREVIEW_MAX_LENGTH` remains declared in six files of `package-paused/webapp-content/messages-demo`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing active.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 81: shared REPO_SEED_FACTOR

`holds` in the paused tree.
`REPO_SEED_FACTOR` remains declared in four files across paused `webapp-forge/seed` and `stress`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing active.
Overtaken by the three later changes:
no.
Another issue in this part: 74.

## 83: duplicate RenderResult in the forge server

`holds` in the paused tree.
`RenderResult` is declared at `worker/render-phase2.ts:31` and `worker/render.ts:46` under
`package-paused/webapp-forge/server`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing active.
Overtaken by the three later changes:
no.
Another issue in this part: 69.

## 84: oxlint ignorePatterns bug report

`holds` as a tracking item.
`doc/troubleshooting/oxlint.md` keeps the report under "Upstream bug:
ignorePatterns resolved from CWD" with no upstream issue link;
the workspace now uses `oxlint.config.ts`,
so no `.oxlintrc.json` user in the tree meets it.
Met by:
a reader's observation (source trace),
not a run.
Lost while it stays:
nothing a user meets today.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 85: tsdown docs contradiction

`no longer holds`.
tsdown is absent from `pnpm-workspace.yaml`,
root `package.json` and every package config
(no `tsdown*` file under `package/`);
builds use rolldown through `package/config/rolldown`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 86: vlt build-metadata bug

`holds` as a tracking item.
`doc/troubleshooting/dependencies.md` keeps the vlt entry with no upstream link;
vlt is in neither `chromapm.plan.jsonc` nor `chromapm.lock.json`,
so no tool run meets it.
Met by:
a reader's observation (source trace),
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 88: consolidate lib/http.ts

`no longer holds`.
Both `lib/http.ts` files (paused `webapp-forge/server` and `messages-demo`)
now re-export the codes from `@monochromatic-dev/const-core`;
`package/const/core/src/http-status.ts` exists.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part: 50.

## 91: PWA terminal validation plan

`no longer holds`.
`HANDOVER.termd-pwa.md` is absent;
the terminal work is `package/terminal/app`,
a Slint desktop terminal over Ghostty's `libghostty-vt`
(`package/terminal/app/README.md`),
not the PWA smooth-scrolling plan.
Met by:
no run;
the plan was replaced by a different architecture.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 92: typesafe-i18n ReDoS

`holds` in the paused consumer.
`doc/troubleshooting/typesafe-i18n-regex-redos.md` records the hang and the `rawString` workaround;
`typesafe-i18n` stays in the `pnpm-workspace.yaml` catalog,
but only `package-paused/webapp-edu/paper2vn` depends on it.
Met by:
a real run (the doc records a 4-minute hang pinned at CPU 100%).
Lost while it stays:
nothing active.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 93: async iterator utilities

`holds`.
`package/async-iter/core/src` holds only `map-iterable-async.ts` (eager `mapIterableAsync`);
the six lazy helpers (`asyncFilter`,
`asyncReduce`,
`asyncTake`,
`asyncSkip`,
`asyncBatch`,
`asyncParallel`) are absent.
Met by:
a plan (`doc/todo/packages.md`),
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 94: array helpers

`holds`.
No generic `shuffle`,
`rotate`,
`partition`,
`difference`,
`intersection`,
`union`,
`zip` or `unzip` helper exists in the active tree;
`package/array-at/core` is a type-level index library.
Met by:
a plan,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 95: object helpers

`holds`.
No generic `pick`,
`omit`,
`mapValues`,
`mapKeys`,
`deepMerge`,
`deepEqual` or typed `fromEntries` helper exists in the active tree.
Met by:
a plan,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 96: PlantUML rendering pipeline

`holds`.
`doc/todo/documentation.md` still lists "Set up PlantUML rendering pipeline" unchecked;
`mise.toml` defines no PlantUML task.
Met by:
a plan,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part: 98.

## 97: API documentation from TSDoc

`holds`.
`doc/todo/documentation.md:41` still lists API documentation generation unchecked;
`mise.toml` defines no `docs:api` task.
Met by:
a plan,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 98: optimize PlantUML SVGs

`holds`.
Depends on 96;
no SVG optimization pass exists.
Met by:
a plan,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part: 96.

## 99: build:js dependency on install

`holds` in a changed form.
Root `mise.toml` `build` is a fanout with no dependency on `prepare`;
`prepareAndBuild` is still a separate task sequencing `prepare` then `build`
(bun was replaced by pnpm).
Met by:
a recorded fresh-clone failure in the TODO,
not a run by this reading.
Lost while it stays:
time,
a fresh clone must run `prepare` first.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 101: Content Security Policy headers

`holds`.
No `Content-Security-Policy` appears in any package source or in `Caddyfile`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
webapps ship without CSP (a security exposure a user meets).
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 102: RSS feed sanitization

`holds`.
`package/rss/app/src/html-item.ts` still sets the anchor `href` from `item.link` with no scheme check
and places `item.description` in a sandboxed `data:text/html` iframe;
no sanitizer exists.
Met by:
a reader's observation (the issue's later comment cites present-tree evidence at `4d1d66a0e244`).
Lost while it stays:
a viewer can follow a `javascript:` link or render untrusted feed HTML.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 103: OPML upload validation

`no longer holds`.
The rss app has no OPML upload endpoint (no upload match in `package/rss`;
the POST route is the ignore list);
OPML sources come from `OPMLS` validated by `OPMLS_SCHEMA` in `opmls.ts`
(only `http:`,
`https:` and `file:` allowed) and parsed by `feedsmith` in `outline.ts`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 104: API rate limiting

`holds`.
No rate limiting exists on webapp endpoints and `Caddyfile` configures none.
Met by:
a reader's observation,
not a run.
Lost while it stays:
no endpoint rate limit (an abuse exposure a user meets).
Overtaken by the three later changes:
no.
Another issue in this part: 144.

## 106: monochromatic new scaffolding

`holds`.
No `monochromatic new` scaffolding command exists;
`package/monorepo-task/cli` is the CI task runner.
Met by:
a plan,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 108: tier 3 dependency audit queue

`holds`.
The Tier 3 list in `doc/audit/README.md:406` still has unchecked items
(for example `type-fest`,
`ts-pattern`,
`nano-spawn`,
`execa`,
`@optique/core`);
the old `AUDIT.md` path no longer exists.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 110: markdownlint-cli2 OOM

`no longer holds`.
`doc/troubleshooting/markdownlint-cli2.md` records the tool's retirement and replacement by `cli-markdown-lint`;
no `markdownlint` appears in `mise.toml`,
`pnpm-workspace.yaml` or root `package.json`;
Markdown is linted by `monochromatic-lint`.
Met by:
a real run (the doc records the OOM).
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 111: extract-refactor guardrail

`holds`.
`doc/planning/extract-refactor-guardrail.md` still reads "Status:
open";
no guardrail hook or check exists.
Met by:
a plan (the past incident),
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 114: pi-safeguard /var/home flag

`cannot tell`.
`doc/troubleshooting/pi-safeguard.md` still records the bug,
but no pinned pi-safeguard version is in `chromapm.plan.jsonc` or `chromapm.lock.json`,
so whether the installed guardrail still flags `/var/home` is not recorded in the tree.
Met by:
a reader's observation (a platform report),
not a run here.
Lost while it stays:
unknown,
nothing on this machine's `~` layout.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 115: tsgolint no-unnecessary-type-assertion

`no longer holds`.
`doc/troubleshooting/tsgolint-no-unnecessary-type-assertion.md` says fixed upstream in tsgolint v0.17.2
and refined in v0.17.3,
and pnpm resolves `oxlint-tsgolint@0.19.0`.
Met by:
a real reproduction recorded in the doc.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 116: dprint exec extension fallback

`holds` as a tracking item.
`doc/troubleshooting/dprint-exec.md` keeps the report with no upstream issue link;
`package/config/dprint/index.json` configures no `exec` plugin.
Met by:
a reader's observation (source trace),
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 117: paper2vn hidden attribute specificity

`holds` in the paused tree.
`package-paused/webapp-edu/paper2vn/src/styles.ts` holds the workaround;
no stylesheet convention covers `[hidden]` in the active tree.
Met by:
a real run (the issue records the overlay staying visible),
not a run here.
Lost while it stays:
nothing active.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 118: bun:test duplicate describe titles

`no longer holds`.
No active package imports `bun:test` (none under `package/`);
`mise.toml` `test:unit` runs the files through `node`;
`doc/troubleshooting/bun-test.md` keeps the record.
Met by:
a real reproduction recorded in the doc.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 119: podman-in-docker deployment config

`holds` in the paused tree.
`package-paused/dev-script/inference-canary-viewer/docker-compose.yml` exists and the package is paused.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing active.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 120: figma browser automation decision

`holds`.
`package/figma/kiwi` and `package/figma/to-penpot` are active;
`doc/troubleshooting/figma-browser-automation.md` records the limitation with "Decision:
no upstream report from us",
and `doc/todo/figma-alternative.md` is still open,
so no decision to keep and fix or to migrate is recorded.
Met by:
a reader's observation (an external tool),
not a run.
Lost while it stays:
nothing code-level,
the decision the issue asks for is open.
Overtaken by the three later changes:
no.
Another issue in this part: 135.

## 121: AI auto-commit system

`holds`.
`doc/todo/ai-auto-commit.md` is still open;
no decision archives or builds it (no auto-commit match under `doc/decision`),
though `AGENTS.md` rule `GCE` already commits before the next step.
Met by:
a plan,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 122: GitHub Actions CI pipeline

`no longer holds`.
`.github/workflows/push-checks.yml` exists and runs the lint,
build and test gates on push,
pull request and merge group.
Met by:
the workflow is present;
no run of it was made by this reading.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 124: route-based code splitting

`holds`.
No active webapp client entry splits routes with dynamic imports
(`package/rss/app/src/client.ts`,
`package/ssg/aquati.cat/src/client/index.ts` and `package/done/app/src/client/inbox.ts` have none).
Met by:
a plan,
not a run.
Lost while it stays:
the first load fetches every screen (slower load a user meets).
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 125: mise task profiling

`holds`.
No profiling task exists in root or package `mise.toml`
(no `profil` match in the root `mise.toml`).
Met by:
a plan,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 126: sideEffects on pure libraries

`holds`.
`sideEffects` is absent from the `package.json` of `package/async-iter/core`,
`package/observable/core`,
`package/numeric-format/core`,
`package/const/core`,
`package/hyperscript/core` and `package/dom/core`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
larger client bundles (a user meets).
Overtaken by the three later changes:
no.
Another issue in this part: 59.

## 127: image and font optimization

`holds` in part.
Webapp images have no AVIF or WebP variants;
`package/ssg/aquati.cat` already ships WOFF2 files in `public/`;
no preload or critical-CSS step exists.
Met by:
a reader's observation,
not a run.
Lost while it stays:
page weight a user meets.
Overtaken by the three later changes:
no.
Another issue in this part: 128.

## 128: bundle-size budgets

`holds`.
No bundle-budget configuration or task exists in the tree.
Met by:
a plan,
not a run.
Lost while it stays:
nothing a user meets directly.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 129: HTTP caching headers

`holds`.
No `Cache-Control` or `ETag` appears in `package/rss/app/src`,
and `package/done/app/src` sets none either;
only the Cloudflare worker,
`package/config/lfs-r2-worker` and the ssg publish path set them.
Met by:
a reader's observation,
not a run.
Lost while it stays:
heuristic browser caching (a user meets).
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 131: memory profiling

`holds`.
No `profile:memory` task and no heap-snapshot tooling exist in `mise.toml` or `doc/`.
Met by:
a plan,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 132: Core Web Vitals

`holds`.
No `web-vitals` dependency or instrumentation appears in any `package/*/*/package.json`.
Met by:
a plan,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 133: secrets management strategy

`no longer holds`.
`doc/philosophy/secrets.md` records the strategy:
an age-encrypted `.env.local.json` through mise sops,
`@monochromatic-dev/env-local-json-core` as the direct reader,
and CI secrets in GitHub Actions;
`doc/decision/env-local-json-store-loading.md` and `package/env-local-json/core` exist.
Met by:
a decision and implementation,
not a run.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 134: VM dev environment provisioner

`holds` in part.
`package/vm-builder/cli` holds `Containerfile`,
`build-and-import.ts` and `dev-vm.ts`;
no first-login provisioner exists (no `provision` match under `package/vm-builder`).
Met by:
a plan,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 135: figma alternative project

`holds` in part.
`doc/decision/vector-design.md` records engine technology decisions,
but `doc/todo/figma-alternative.md` is still open and no decision on pursuing,
deferring or folding the project is recorded there.
Met by:
a plan,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part: 120.

## 136: Subresource Integrity

`holds`.
No `integrity=` attribute appears in package sources or HTML.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing today if every resource is local;
the risk stays.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 137: rolldown import attributes

`cannot tell`.
Upstream `rolldown/rolldown#2758` is closed as completed (closed 2026-11-19),
but `package/rolldown-plugin/import-attributes` is still in the tree
and used by `package/done/variant-postcss`;
whether the installed rolldown now needs the plugin is not recorded in the tree
(the doc's status is 2026-09-09).
Met by:
a reader's observation (source trace),
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 138: mise watch flag dropping

`cannot tell`.
`doc/troubleshooting/mise-watch.md` records the bug for mise 2026.3.8 with an unfiled draft upstream issue;
this machine reports mise 2026.12.8,
and no direct `watchexec` workaround remains in `mise.toml`.
Met by:
a real run recorded in the doc,
not by this reading.
Lost while it stays:
unknown.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 140: node: imports in client bundles

`holds`.
`doc/troubleshooting/bundling.md` records only the manual environment-check workaround;
no automated check catches `node:` imports in a client bundle.
`package/logger/core/src/sink/file-append.ts` imports `node:fs/promises` statically,
and whether a browser build still prints the CORS error needs a build this run did not run.
Met by:
a reader's observation (discovered in a browser run),
not a run here.
Lost while it stays:
console noise if the import leaks into a client bundle.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 141: iOS Safari touch-action

`holds` in part.
`doc/troubleshooting/ios-safari-touch.md` exists and is indexed in `doc/troubleshooting/README.md`;
`package/doodle-widget/app/src/client/pointer-handlers.ts:284` listens for `pointercancel`,
but no package README or `AGENTS.md` references the doc.
Met by:
a reader's observation (external platform behaviour),
not a run.
Lost while it stays:
touch gestures on iOS on surfaces with `touch-action: none` (a user meets).
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 144: Caddyfile hardening

`holds`.
`Caddyfile` is 15 lines,
all comments (its exa-search block is paused);
no security headers or TLS hardening are configured.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets today,
deployment hardening only.
Overtaken by the three later changes:
no.
Another issue in this part: 104.

## 145: pi compaction empty summary

`cannot tell`.
`doc/troubleshooting/pi-compaction-empty-summary.md` records the bug for pi 0.70.6;
the catalog now requires `@earendil-works/pi-coding-agent` `>=1.10.0`,
and the doc records no fix status or upstream link.
Met by:
a real run (the doc records the blank summary).
Lost while it stays:
unknown.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 148: dependency blocklist refresh

`holds`.
`.pnpmfile.mjs` and `.pnpmfile.policies.json` exist;
no blocklist audit task exists in `mise.toml`.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing a user meets.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 149: gh CLI and mise shim incompatibility

`no longer holds`.
Tool management is chromapm's since 2026-12-14 (`doc/decision/chromapm-adoption.md`);
`gh` is in neither `chromapm.plan.jsonc` nor `chromapm.lock.json`,
and `mise.toml` has no hook running `gh auth setup-git`,
so the `mise upgrade gh` path the issue names is gone.
Met by:
a reader's observation (source trace),
not a run.
Lost while it stays:
nothing.
Overtaken by the three later changes:
yes,
by chromapm replacing mpm-shadow
(tool installation and upgrade moved to chromapm).
Another issue in this part:
none.

## 151: stylelint missing postcss-html dependency

`no longer holds`.
stylelint was removed on 2026-10-04 (`doc/decision/remove-stylelint.md`,
commit `f1bca05`);
`pnpm-workspace.yaml` mentions stylelint only in comments
and has no `postcss-html` `packageExtensions` entry.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 152: JSONC parser rationale

`no longer holds`.
The JSONC parser is `package/jsonc-edit/core-ts`,
whose README names the choice and `doc/decision/jsonc-edit-parser-foundation.md`;
`doc/troubleshooting/toml.md` names `package/jsonc-edit/core-ts` as its motivation,
and `package-paused/module/es` is paused.
Met by:
a reader's observation,
not a run.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 153: exa-search replicating element TODO

`holds` in the paused tree.
`package-paused/webapp-search/exa-search/src/client-dom.ts:217` still holds the TODO.
Met by:
a reader's observation (a TODO in code),
not a run.
Lost while it stays:
nothing active.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 156: MDX lowercase JSX tags

`holds`.
`doc/troubleshooting/mdx.md` records the behaviour and workaround;
the upstream draft is unfiled ("kept as reference;
revise before filing");
`package/ssg/aquati.cat/package.json` depends on `@mdx-js/mdx`.
Met by:
a reader's observation (an external tool),
not a run.
Lost while it stays:
an author using a lowercase tag gets inert HTML (a user meets).
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 159: release versioning and publishing

`no longer holds`.
`doc/decision/npm-publishing.md` records the publishing decision;
`.changeset/config.json`,
`.github/workflows/npm-publish.yml` and `.github/workflows/npm-release.yml` exist.
Met by:
the issue's comment records the decision landed on 2026-09-06.
Lost while it stays:
nothing.
Overtaken by the three later changes:
no.
Another issue in this part:
none.

## 164: VS Code WSL bind mounts

`holds`.
`doc/troubleshooting/vscode.md` documents the bind-mount workaround and records "no upstream report";
no mise task creates the mounts and the doc does not mark the workflow manual-by-design.
Met by:
a reader's observation (external host tool behaviour),
not a run.
Lost while it stays:
nothing outside WSL;
time for WSL users.
Overtaken by the three later changes:
no.
Another issue in this part:
none.
