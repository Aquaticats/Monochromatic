# Wishes from May that still hold, first half

Status:
unapproved and non-final.
A Pi writer run read the issues with `gh api repos/Aquaticats/Monochromatic/issues/<number>`
and checked the named paths against the worktree at commit `899cebcb002` on 2026-12-17.
No build,
test,
browser run or mutation ran;
the new page was linted clean with `task-run lint:monochromatic-lint`.
`origin/main` at `c7950caebb0` has twenty later commits,
and none of them touches a path cited here.
Each claim below rests on the cited source or document line.

## 37: package manifests for statusline, research-agent and islands-black

`statusline` and `islands-black` have both `package.json` and `mise.toml`
(`package/claude-code-plugin/statusline/package.json`,
`package/intellij-plugin/islands-black/package.json`).
`package/claude-code-plugin/research-agent` still has neither,
but the package README records the decision for that directory at `package/claude-code-plugin/README.md:198-203`:
"research-agent:
not a hook handler;
ships only an agent definition.
Its directory stays as-is;
no shim or handler module needed.
No work needed."
Verdict:
`overtaken` by that package README decision;
the two manifests landed and the remaining directory is deliberately left as-is.

## 46: generated plugin entry shells

Seven shells became ten,
and the chosen layout is recorded as an ADR at `package/claude-code-plugin/README.md:281-310`.
It rejects generated install roots and says the shims are hand-written because "About four lines of genuine content;
the rest is mechanical scaffolding that does not drift."
`doc/decision/file-enforcer-rust-rewrite.md:56-61` also replaced `file-enforcer.config.ts`
with fixed Rust rule kinds read from `file-enforcer.config.jsonc`,
and `file-enforcer.config.jsonc` has no rule for these `src/index.ts` files.
Verdict:
`overtaken` by the per-plugin ADR and the file-enforcer rewrite.

## 96: PlantUML rendering pipeline

`doc/todo/documentation.md:29` still lists "Set up PlantUML rendering pipeline" unchecked,
the only PlantUML fences are in `doc/todo/cli-tools.md:44-89`,
and neither `mise.toml` nor `task.ts` defines a PlantUML task.
No entry in `doc/decision/` or `doc/handover/questions-for-the-owner.md` settles it.
Verdict:
`holds and large`;
the owner first has to choose build-time rendering against editor-side rendering
and who owns the docs pipeline before a renderer or diagram can be added.

## 97: API documentation from TSDoc

`doc/todo/documentation.md:41` still lists API documentation generation unchecked,
and no `docs:api` task exists in `mise.toml` or `task.ts`.
The issue's first target,
`module/es`,
is paused at `package-paused/README.md:91`
and `doc/decision/jsonc-edit-parser-foundation.md:13` calls it paused.
Verdict:
`holds and large`;
the owner first has to choose the output format,
the renderer (TypeDoc against a custom script) and the versioning strategy,
and name an active target in place of the paused `module/es`.

## 98: PlantUML SVG optimization

`doc/todo/documentation.md:64` still lists "Create automated SVG optimization pipeline" unchecked,
and no SVG optimizer exists in the tree;
the issue itself depends on the PlantUML pipeline in issue 96.
No decision record settles either question.
Verdict:
`holds and large`;
the PlantUML rendering decision of issue 96,
and its owner decision,
come first,
then whether an `svgo` or Bun pass is added.

## 108: tier 3 dependency audit queue

`doc/audit/dependency-security.md:416-533` still carries the Audit Queue and its Tier 3 list unchecked,
although `AUDIT.md` is gone and the queue is noted at `doc/audit/dependency-security.md:421-440`
as "a historical record" with names that no longer match any dependency.
Remaining active dependencies named there include `type-fest`,
`ts-pattern`,
`dot-prop`,
`nano-spawn`,
`@csstools/css-tokenizer`,
`string-dedent`,
`opentype.js`,
`browserslist` and the rehype and remark packages.
`doc/decision/cli-arg-validation.md:7-10` deprecates the Optique entries across the workspace.
Verdict:
`holds and large`;
the owner first decides whether the historical audit queue is resumed or retired,
and who runs the remaining source audits,
since replacing any failing dependency changes manifests.

## 125: mise task profiling

`doc/decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md`
(accepted by the owner on 2026-12-16) says "Pants becomes the owner of the tasks"
and records the measured task timings.
`doc/handover/questions-for-the-owner.md:45-62` says "Once Pants runs the tasks,
none of this touches this repository any more."
`doc/todo/performance.build.md:13` is unchecked and no profiling task exists.
Verdict:
`overtaken` by the Pants migration decision;
profiling and optimising `mise` tasks is no longer the work.

## 126: sideEffects on pure libraries

`package/async-iter/core/package.json` and `package/hyperscript/core/package.json` still lack a `sideEffects` field,
as do many active library manifests,
while `module/es` is now paused (`package-paused/README.md:91`).
No entry in `doc/decision/` or `doc/handover/questions-for-the-owner.md` settles the policy.
Verdict:
`holds and large`;
the owner first decides which packages are pure enough for `sideEffects` false against an array of side-effect files,
and whether `file-enforcer` should own the field,
then the audit and the webapp bundle measurement follow.

## 128: bundle-size budgets

`doc/todo/performance.bundle.md:18` still lists "Create bundle size budgets and enforcement" unchecked,
no budget configuration exists,
and `package/page-weight/cli/README.md:90-98`
describes only the manual `node package/page-weight/cli/src/index.ts path/to/dist` audit.
The issue comment of 2026-06-04 removed `ready-for-agent` because it
"requires setting per-webapp budget policy values without specified thresholds."
Verdict:
`holds and large`;
the owner must set the per-webapp budget thresholds first.

## 136: Subresource Integrity

`doc/todo/security.md:75` still lists SRI unchecked,
no `integrity` attribute appears in package sources,
and the active webapps load no external script,
stylesheet or font:
`package/ssg/aquati.cat/src/style/global.ts:25` declares self-hosted fonts,
`package/ssg/aquati.cat/src/style/icons.ts:4` names a pre-subsetted `materialSymbols.woff2`,
and `package/ssg/aquati.cat/src/template/head.ts:149-200` uses local paths.
The build-time check is missing,
and the webapps have separate HTML builders.
Verdict:
`holds and large`;
the owner first decides where a shared check lives or whether external resource tags are banned outright.

## 140: node: imports in client bundles

`doc/troubleshooting/bundling.md` still documents the manual workaround,
and `package/config/rolldown/src/bundle-import-resolution.ts` only refuses unresolved bare imports
(`package/config/rolldown/README.md:98-109`).
Nothing rejects `node:` imports in `CLIENT_ALWAYS_BUNDLE` client bundles
(`package/config/rolldown/src/index.client.ts:17-25`).
The issue comment of 2026-12-17T01:42:06Z says:
"Read on 2026-12-16 with fresh builds:
no built file for the browser imports a `node:` module on a path a browser takes,
so nobody is hit today.
The check that would keep it so is still missing,
so this stays open."
Verdict:
`holds and small`;
add a client-bundle guard for `node:` imports beside `bundle-import-resolution.ts`,
attach it in `index.client.ts`,
and add its unit test,
three files.

## 164: VS Code WSL bind mounts

`doc/troubleshooting/vscode.md:62-90` still documents the manual `sudo mount --bind` setup and cleanup,
no `mise` task creates the mounts,
and `doc/troubleshooting/vscode.md:166-172` records "Decision:
no upstream report.
The bind-mount workaround is simple,
reversible,
and survives reboots once `/etc/fstab` is updated."
It does not mark the workflow manual-by-design as the issue's alternative asks.
Verdict:
`holds and small`;
the change is one doc sentence in `doc/troubleshooting/vscode.md` marking the bind-mount workflow
manual-by-design and saying a task would need sudo.

## 168: native TypeScript pnpmfile support

`doc/troubleshooting/pnpmfile.md:102-114` records pnpm loading only `.cjs` and `.mjs` pnpmfiles,
`:118-127` records upstream `pnpm/pnpm#2728` still open since 2020,
and `:262-286` records "Decision:
no upstream report.
The JSDoc approach matches the ecosystem norm and the project preference.";
`:181-218` rejects a TS-strip generator.
`.pnpmfile.mjs` remains the hook.
Verdict:
`overtaken` by that recorded decision;
the tracking and migration plan was rejected in favour of the JSDoc `.pnpmfile.mjs`.

## 201: migrate exa-search from Exa to Linkup

`package-paused/webapp-search/exa-search` is still Exa-branded
(`package-paused/webapp-search/exa-search/package.json:4`,
`README.md`),
and it was paused on 2026-05-25 by `e26035dbb2`.
`package-paused/README.md:3-7` says paused packages are "temporarily set aside,
not abandoned ... not part of the active workspace",
and `:137` lists `webapp-search/exa-search`.
`package/search-fetch/pi-plugin/README.md:90-92` covers a different DeepSeek,
Exa and Linkup search surface.
Verdict:
`holds and large`;
the owner first decides whether to un-pause the package,
and only then can the Exa-to-Linkup migration be built.

## One line for each issue

- 37:
  `overtaken` by `package/claude-code-plugin/README.md:198-203`,
  which says research-agent's "directory stays as-is ... No work needed";
  statusline and islands-black have their manifests.
- 46:
  `overtaken` by the per-plugin ADR at `package/claude-code-plugin/README.md:281-310` and `doc/decision/file-enforcer-rust-rewrite.md:56-61`,
  which replace `file-enforcer.config.ts`.
- 96:
  `holds and large`;
  the owner first chooses build-time rendering against editor-side rendering (`doc/todo/documentation.md:29`,
  no PlantUML task).
- 97:
  `holds and large`;
  the owner first chooses format,
  renderer,
  versioning and an active target,
  since `module/es` is paused (`package-paused/README.md:91`,
  `doc/todo/documentation.md:41`).
- 98:
  `holds and large`;
  waits on the issue 96 PlantUML pipeline decision (`doc/todo/documentation.md:64`,
  no optimizer in tree).
- 108:
  `holds and large`;
  the owner first decides whether to resume or retire the historical queue at `doc/audit/dependency-security.md:416-533`;
  Optique entries are deprecated by `doc/decision/cli-arg-validation.md:7-10`.
- 125:
  `overtaken` by `doc/decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md:18` ("Pants becomes the owner of the tasks").
- 126:
  `holds and large`;
  the owner first decides the `sideEffects` policy and its owner for many active manifests lacking the field,
  including `package/async-iter/core/package.json` and `package/hyperscript/core/package.json`.
- 128:
  `holds and large`;
  the owner must set per-webapp budget thresholds (issue comment of 2026-06-04;
  `doc/todo/performance.bundle.md:18`;
  `package/page-weight/cli/README.md:90-98` is manual).
- 136:
  `holds and large`;
  no external loads remain (`package/ssg/aquati.cat/src/style/global.ts:25`,
  `icons.ts:4`),
  and the owner first decides where a shared check lives or whether external resource tags are banned (`doc/todo/security.md:75`).
- 140:
  `holds and small`;
  add a `node:` import guard beside `package/config/rolldown/src/bundle-import-resolution.ts` and attach it in `index.client.ts` with its unit test,
  three files;
  the issue comment says the check is still missing and it stays open.
- 164:
  `holds and small`;
  add one sentence to `doc/troubleshooting/vscode.md` marking the bind-mount workflow manual-by-design (the doc already has the manual setup and "Decision:
  no upstream report" at `:166-172`).
- 168:
  `overtaken` by `doc/troubleshooting/pnpmfile.md:284-286` ("Decision:
  no upstream report") and `:181-218` (the TS-strip generator stays rejected).
- 201:
  `holds and large`;
  `package-paused/webapp-search/exa-search` is paused by `e26035dbb2` (`package-paused/README.md:3-7,137`),
  and the owner first decides whether to un-pause it before migrating to Linkup.
