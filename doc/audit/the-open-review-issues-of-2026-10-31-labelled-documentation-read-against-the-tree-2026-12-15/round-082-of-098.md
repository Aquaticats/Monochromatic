# Round 082 of 098 documentation review with lost-while-it-stays classes

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

This file records the review of the twenty open `documentation` issues of round 082 of 098 against today's `origin/main` tree,
with a verdict,
evidence,
real-run status and lost-while-it-stays class for each issue.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.
This review cites no owner acceptance,
rejection or requested edits;
the owner's choices of 2026-12-15 set only the read and close policy.

Every verdict rests on reading the named paths with `git show origin/main:<path>` and `git grep` at `origin/main`;
no repository file was changed and nothing was posted to GitHub.
Real-run status is judged by the issue's own evidence:
none of these twenty issues reports a real run meeting its state,
so each entry reads `a reader's observation`.

## Counts

- `holds`: 19.
- `no longer holds`: 1.
- `cannot tell`: 0.

## Entries

### Issue 5381

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/tsc-json-include-glob.md:28` still cites
"`writeFile(CACHE_FILE, result)` in `package/config/tofu/src/fetch_ips.ts:418`",
while `package/config/tofu/src/fetch_ips.ts` has 107 lines and holds neither `writeFile` nor `CACHE_FILE`.
The write stands at `package/config/tofu/src/fetch_tor_relays.ts:380` (`await writeFile(`),
with `CACHE_FILE` at line 381 and `const result = ips.join(',',);` at line 379.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader checking the root cause is sent to a line that does not exist in a file holding no such call,
a wrong place rather than a search,
so the costlier of the two classes that fit.

### Issue 5382

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/slint-flickable-flexbox-layout-loop.md:8` reads
`The app now uses the Slint 1.17.0 crates.` and line 9 reads `io release,`.
`doc/troubleshooting/slint-flickable-smooth-scroll.md` splits the token at lines 16 to 17,
155 to 156,
166 to 167 and 232 to 233.
`doc/troubleshooting/slint-lsp-experimental-features.md:182` and
`doc/troubleshooting/slint-parley-icu-cjk-segmentation.md:173` split `crates.` from `io`.
`doc/troubleshooting/toml.md:43` splits them too,
and `doc/troubleshooting/testing.md:32` and line 85 split `bun:` from `test's reporter`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The splits break rule `MD1` and render `crates. io` and `bun: test`,
wording a reader still understands.

### Issue 5383

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/slint-size-constraints.md:102` still reads
"`package/ide/app/ui/app.slint` now constrains the sidebar with equal minimum and maximum widths,",
and line 104 reads "This preserves its current fixed 256px allocation;".
The tree holds `sidebar-requested-width: 256px;` at `package/ide/app/ui/app.slint:72`
and `private property <length> sidebar-minimum-width: 160px;` at line 78,
and line 366 binds `min-width` to `root.sidebar-minimum-width` against `max-width` at line 368.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the described "equal minimum and maximum widths" fix would not reproduce the committed markup,
and the record's own rejected patterns say the compiler refuses that shape.

### Issue 5384

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/toml-eslint-parser-default-version.md:12` still cites
`package/toml-edit/core/src/parse-toml-edit.ts:116` as forwarding `undefined`,
and the quoted `return parseTOML(` body lives at `package/toml-edit/core/src/safe-parse.ts:48`,
with the ternary at line 50.
`parse-toml-edit.ts:116` today reads TSDoc prose ending "rebuilds text from the AST",
and `parseTomlEdit` delegates through `safeParse({` at line 155.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The named line holds documentation prose rather than the quoted code,
so a reader checking the record at the named anchor cannot reproduce the excerpt.

### Issue 5385

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/stop-reminder-deontic-modal-false-positives.md:25` names `uncertainty-phrases.ts` bare,
line 48 names `uncertainty.unit.test.ts` bare and line 55 names `uncertainty-citations.ts` bare,
with no directory and no line for any of the three.
The files live under `package/claude-code-plugin/source/src/handler/stop-reminder/`,
where `uncertainty-phrases.ts:50` holds `'should be',`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The three claims are true and checkable,
but a reader must search the tree for each named file,
and no statement is wrong.

### Issue 5386

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/wine-winewayland-raw-modes-oversize-unity-fullscreen.md:360` opens a `~~~md` fence,
and line 403 carries `~~~md` where a closing fence may carry no info string,
so the fence stays open to the file's end at line 445.
The heading "### Upstream filing decision" at line 405 and the outcome sentence at line 437 render as literal code.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The rest of the record renders as code and its links lose their definitions,
a fence defect against rule `MD3` while every word stays readable and no claim changes.

### Issue 5388

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/web-storage-sink-main-thread-cost.md:61` still cites
`package/logger/core/src/sink/session-storage.ts:245` in a 140-line file,
and line 78 cites `package/logger/core/src/create-logger.ts:193`,
which is a TSDoc line there.
The `sessionStorage` write the excerpt describes stands at `package/logger/core/src/sink/session-storage-store.ts:148`,
passing `batch`.
The quoted `const trackedWrite = trackWrite({` at doc line 81 appears nowhere in `package/logger/core/src/`,
where `trackWrite` survives only in a comment at `create-logger.unit.test.ts:828`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The first anchor names a line past the end of a 140-line file and the second quotes a call that exists nowhere,
so a reader checking either claim finds no code where the record says it is.

### Issue 5389

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/typeguards.md:78` still reads `the table below summarises the dominant findings.`,
and line 80 `Behaviour by guard signature and caller's input type:` introduces a bullet list.
The file holds no `<table>` and no pipe table row at all.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The pointer is a leftover of a converted table and breaks rule `WR5`,
while the bullets it names stand directly under it and mislead nobody.

### Issue 5390

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/typescript-is-tuple-type-tuple-reference.md:1` ends its heading at
"answers true for tuple references",
so line 2 holds `that 7.0.2 answered false,` as body text under the title.
`doc/troubleshooting/typescript-instantiated-tuple-serialization.md:1` ends its heading at
"panics on an instantiated generic tuple",
so line 2 holds `interface conversion: checker.TypeData is *checker.TypeReference, not *checker.TupleType`
as body text under the title.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The trailing lines render as an ordinary paragraph under each title,
a layout defect against rule `MD6` while every word stays present and no claim changes.

### Issue 5391

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/vscode.md:145` still heads the section "## Why we do not file this upstream",
with five numbered items whose `4.  **Will they likely fix it?` stands at line 160
and `5.  **Have we prototyped a minimal fix?` at line 163.
The fourth of the skill's six constraints,
"Would the repo welcome our contribution?",
is absent.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The decision stands and the recorded answers stay readable,
while only the heading and the numbering depart from the skill's checklist.

### Issue 5398

Verdict:
`holds`.
Evidence:
`package/music-player/truepeak-core.bench/analysis/` holds 17 scripts,
while `package/music-player/truepeak-core.bench/mise.toml` declares six tasks and none runs a script or creates `out/`.
`package/music-player/truepeak-core.bench/README.md:84` says mise.toml "defines this package's tasks.",
and the README never mentions `analysis/`.
Scripts such as `package/music-player/truepeak-core.bench/analysis/adaptive.mjs:17` read `'../out/tracks-fine.jsonl'`,
an `out/` folder that `.gitignore` lists as `/out` and that no task produces.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Someone wanting the analysis half must search the package and infer the stage order that produces `out/`;
no documented instruction is wrong,
but the steps are missing.

### Issue 5400

Verdict:
`holds`.
Evidence:
`package/music-player/truepeak-core.bench/src/buckets.rs:9` still ends the module header with "never path text).",
while line 172 defines `fn bucket_from_extension(path: &str) -> Bucket`
and line 377 falls back with `.unwrap_or_else(|| return bucket_from_extension(&track.path));`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The header states that buckets never come from path text,
while the loader classifies any track missing from the tag sweep by its extension.

### Issue 5401

Verdict:
`holds`.
Evidence:
`package/mcp/stdio/src/tool-schema.ts:216` still builds a message saying the tool
"declares a union whose branches are not all objects",
and throws it at line 219 when `branches.length === 0`,
after line 211 `const branches = converted.anyOf ?? [];`.
The comment at line 209 reads "Union branches the converter produced,
absent when the schema is not a union."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A non-union schema reaching this path gets a diagnostic naming a union that was never declared,
sending the author after branches that do not exist.

### Issue 5412

Verdict:
`holds`.
Evidence:
Commit `9bd54516b0` fixed the two named manifests:
`package.json:10` and `package/git-executable/core/package.json:37` now read
`https://github.com/Aquaticats/Monochromatic.git`.
169 tracked files still carry `github.com/Aquaticat/`,
among them `package/doodle-widget/app/src/source-url.ts:21` as
`const FALLBACK_REPO_URL = 'https://github.com/Aquaticat/Monochromatic';`
and eight manifests under `package-paused/` and `package-deprecated/`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
GitHub's rename redirect resolves the old URLs,
the shipped manifests and homepage metadata carry the canonical slug,
and a stale quoted identifier misleads nobody.

### Issue 5418

Verdict:
`holds`.
Evidence:
`package/async-time/core/README.md:1` still reads "## module-async-time",
while `package/async-time/core/package.json:3` names the package `@monochromatic-dev/async-time-core`.
`package/or-throw/core/README.md:1` carries the same "# module-or-throw" form.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A stale heading prefix is wording the manifest corrects in the same package,
and nothing a reader does depends on the heading.

### Issue 5422

Verdict:
`holds`.
Evidence:
`package/dom/core/README.md:18` still reads "Public exports are source-only:",
and lines 21 to 23 call the `dist/` build "not part of the public surface".
`package/dom/core/package.json:7` maps `"."` to `"default": "./dist/final/neutral/index.mjs"` at line 9,
and line 15 lists `"dist/final"` under `"files"`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The README calls the built dist not public while the package's root export resolves straight to it,
so a consumer following the document reaches the artifact it disowns.

### Issue 5423

Verdict:
`holds`.
Evidence:
`package/dom/core/src/prompt.ts:44` still opens an oxlint-disable range over
`export async function prompt(` at line 71,
and its matching enable comment stands at line 241,
after the whole function body.
The disable now precedes the TSDoc at line 45 rather than sitting between TSDoc and declaration.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The suppression range departs from rule `LN6`'s shape and silences the whole body,
a lint-layout matter that misleads nobody.

### Issue 5431

Verdict:
`holds`.
Evidence:
`package/agent-harness-shared/advisor/src/config.ts:330` still carries
"@mutates error - `Error.isError` can inspect runtime-owned error capability".
`package/agent-harness-shared/advisor/src/advisor-client.ts:93` carries
"@mutates ctx - provider lookup can inspect model-registry host state",
and `package/agent-harness-shared/advisor/src/run-preparation.ts:42` carries
"@mutates options - scope and session capabilities are read through the host".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Each tag's own text names an inspection or a read and breaks rule `JCH`,
while no reader is misled about a runtime effect.

### Issue 5439

Verdict:
`no longer holds`.
Evidence:
Commit `5def988318` of 2026-12-06 changed the unit tests to import the built artifact,
so `package/agent-harness-shared/session-discovery/src/procfs.unit.test.ts:9` now reads
`} from '../dist/final/node/index.mjs';`,
as do `session-discovery.unit.test.ts:11`,
`mapping.unit.test.ts:10` and `test-support.ts:12`.
That matches `package/agent-harness-shared/session-discovery/mise.toml:38`,
`description = "Build the node bundle, then run every *.unit.test.ts against the built dist"`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The description the issue called false now states what the tests do.

### Issue 5445

Verdict:
`holds`.
Evidence:
`package/figma/kiwi/RESEARCH.md:126` and line 389 still open raw `<table>` blocks,
closing at lines 176 and 429,
against rule `MD5`,
which forbids HTML tables.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The tables render correctly and carry no wrong content;
only the rule is broken.
