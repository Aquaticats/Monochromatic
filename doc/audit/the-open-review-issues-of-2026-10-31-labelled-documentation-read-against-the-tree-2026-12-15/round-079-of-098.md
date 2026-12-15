# Round 079 of 098 documentation review verdicts

This file records the verdicts of a documentation pass over the twenty open review issues of round 079 of 098,
read against `origin/main` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.
No repository file was changed and nothing was posted to GitHub.

## Counts

- `holds`:
  18
- `no longer holds`:
  2
- `cannot tell`:
  0

## Entries

### Issue 5243

Verdict:
`holds`.
Evidence:
`package/pnpm-override/shim-ungap-structured-clone/README.md:30` reads
`See TROUBLESHOOTING.dependencies.md for the audit trail`,
a path that does not exist at the repository root on `origin/main`.
`pnpm-workspace.yaml:330` points at `doc/troubleshooting/dependencies.md`,
which carries sections for `node-domexception` at line 567 and `proper-lockfile` at line 1243
but has no occurrence of ungap or structured-clone.

Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The README names an absent path and the override comment's trail ends at a document that never mentions the shim,
so a reader seeking the version evidence finds neither.

### Issue 5244

Verdict:
`holds`.
Evidence:
`package/pnpm-override/shim-ungap-structured-clone/index.d.cts:1` still reads `declare const _: <T,>(value: T,) => T;`,
while `package/pnpm-override/shim-ungap-structured-clone/README.md:5` calls it `API-compatible`
and line 25 says `so re-exporting the global is API-equivalent`.
The README mentions the omitted named exports at lines 26 to 28
but says nothing about the missing second options argument,
and the declaration carries no TSDoc stating the supported subset.

Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A TypeScript consumer trusting the API-equivalent claim and passing `lossy` or `json` gets a compile error the README never predicts.

### Issue 5245

Verdict:
`holds`.
Evidence:
`package/pnpm-override/shim-ungap-structured-clone/index.d.cts:1` is `declare const _: <T,>(value: T,) => T;`
and line 2 is `export = _;`,
with no TSDoc above the declaration and the single-character name `_`.

Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The declaration has no doc comment and uses a single-letter name,
breaking the TSDoc and naming rules,
while the signature itself is accurate and nobody is misled.

### Issue 5251

Verdict:
`holds`.
Evidence:
`package/pnpm-override/stub-silent/README.md:3` reads `Ready to publish.`,
`package/pnpm-override/stub-silent/package.json:5` sets `"private": false`,
line 33 opens `"publishConfig": {`,
and `version` at line 27 is `"0.0.0"`.
`.changeset/config.json:46` lists `@monochromatic-dev/pnpm-override-stub-silent` in its `ignore` array.

Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A maintainer following the README would try to publish an unversioned package that the changeset configuration never versions.

### Issue 5253

Verdict:
`no longer holds`.
Evidence:
commit `74108a4b667d5c839520432540b6d9c1a9465bb1` changed the thrown message.
`package/pnpm-override/stub-throwing/index.cjs:4` now reads
`[blocked-dep] This package was blocklisted in .pnpmfile.policies.json `,
`package/pnpm-override/stub-throwing/README.md:11` says the error names that policy table,
and `doc/dependency-blocklist.md:76` says the stub names the policy file,
all of which match the present name `.pnpmfile.policies.json`.

Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The message now names the existing policy table and the blocklist document instead of the joined path.

### Issue 5256

Verdict:
`holds`.
Evidence:
`package/pnpm-override/stub-throwing/index.d.cts:1` is `declare const _: never;`
and line 2 is `export = _;`,
with no TSDoc above the declaration.

Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The never type is deliberate and correct for a module that throws at load,
but the missing TSDoc and the name `_` break the declaration and naming rules without misleading anyone.

### Issue 5265

Verdict:
`holds`.
Evidence:
`package/rolldown-plugin/import-attributes/tsconfig.json:8` still excludes `src/fixture/**`,
and `package/rolldown-plugin/import-attributes/src/fixture/text-modules.d.ts:8` declares `module '*.sql'`.
Its only consumer,
`package/rolldown-plugin/import-attributes/src/fixture/entry-static.ts:1`,
sits in the same excluded tree.

Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ambient declaration is dead text in an excluded fixture tree that no package check reads,
and nothing in the build or tests is wrong.

### Issue 5274

Verdict:
`holds`.
Evidence:
`package/search-fetch/mcp/README.md:53` and line 54 tell hosts to read the full text with `resources/read`
and list it with `resources/list`,
and the section from line 43 to line 57 states no capacity or eviction.
`package/search-fetch/mcp/src/index.ts:55` sets `const RESPONSE_STORE_CAPACITY = 32;`,
and `package/search-fetch/mcp/src/response-store.ts:174` evicts the oldest entry with `while (responses.size > capacity) {`.

Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A host that cites an older resource URI follows the README and receives a read failure with no documented bound or expiry.

### Issue 5284

Verdict:
`holds`.
Evidence:
`package/terminal/app/README.md:184` through line 187 say the `build`,
`build:debug` and `run` mise tasks copy `libghostty-vt.so*` from Cargo's build output.
The copy lives in `stage:runtime-libs:release` at `package/terminal/app/mise.toml:203`
and `stage:runtime-libs:debug` at line 211,
and each copies three fixed names,
as at `package/terminal/app/mise.toml:140` and `package/terminal/app/task.ts:159` and line 451.

Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must open `mise.toml` and `task.ts` to learn the actual staging tasks and exact soname list the README misnames as a glob on the wrong tasks.

### Issue 5287

Verdict:
`holds`.
Evidence:
`package/terminal/app/README.md:164` states the Slint UI uses `JetBrains Mono`,
and `package/terminal/app/ui/app.slint:53` sets `terminal-font-family: "JetBrains Mono"`.
`package/terminal/app/Containerfile:35` installs `noto-fonts noto-fonts-cjk`
and `package/terminal/app/Containerfile.release:28` installs `fonts-noto-core fonts-noto-cjk`;
no container image installs JetBrains Mono and the README states no host font requirement.

Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
On a host without JetBrains Mono the UI silently falls back to the face the paragraph rejects,
so cell metrics and prompt spacing come out wrong with no diagnostic.

### Issue 5289

Verdict:
`holds`.
Evidence:
`package/test-fixture/css-imported-no-exports/README.md:7` and line 8 still say the pairing verifies resolution
when the dependency relies on `main` rather than subpath exports.
The consumer `package/test-fixture/css-importing-filepath/src/main.css:1` and line 2 import two `src/` paths,
and `package/css/cli/src/package-resolver.ts:507` consults `style` and `main` only under `if (subpath === '.') {`,
while line 535 takes the direct-file branch under `if (subpath !== '.') {`.
`package/test-fixture/css-imported-no-exports/package.json:8` still declares `"main": "src/index.css"`,
which no file reads.

Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The README tells a maintainer that `main` resolution is verified by the fixture,
while the tests never read `main` and it can be renamed or deleted unnoticed.

### Issue 5291

Verdict:
`holds`.
Evidence:
`package/test-fixture/css-imported/README.md:3` says only that the package exports CSS via its `package.json` `exports` field,
and lines 5 to 8 name the mixins without naming a subpath.
`package/test-fixture/css-imported/package.json:10` and line 11 declare `./index.css` and `./mixin.css`,
`package/test-fixture/css-importing/src/main.css:1` and line 2 are the two consumer imports,
and `package/test-fixture/css-imported/src/index.css:1` imports `./mixin.css`.

Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must open `package.json` and both stylesheets to learn the two import strings and what each subpath carries.

### Issue 5293

Verdict:
`holds`.
Evidence:
`package/test-fixture/css-importing-filepath/README.md:3` through line 8 never mentions the sibling arm
or a lockstep copy.
The bodies of `package/test-fixture/css-importing-filepath/src/main.css:4` through line 16
and `package/test-fixture/css-importing/src/main.css:4` through line 16 are identical,
and `package/css/cli/README.md:210` says `Both strategies run identical assertions:`
without recording that the two entry stylesheets are hand-written twins.

Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The two bodies are identical today and nobody is misled,
but a future edit to one arm would leave the other arm testing a different stylesheet because the invariant is unrecorded.

### Issue 5294

Verdict:
`holds`.
Evidence:
`package/css/cli/README.md:204` and line 207 name `test-css-importing`,
`test-css-imported`,
`test-css-importing-filepath` and `test-css-imported-no-exports`,
without the `fixture` segment.
The manifests declare `@monochromatic-dev/test-fixture-css-importing` at
`package/test-fixture/css-importing/package.json:3`
and `@monochromatic-dev/test-fixture-css-importing-filepath` at
`package/test-fixture/css-importing-filepath/package.json:3`.

Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the documented package name finds no package by that name and must map it to the declared manifest name.

### Issue 5298

Verdict:
`holds`.
Evidence:
`package/test-fixture/css-importing/README.md:3` and line 4 say the fixture imports from `test-fixture-css-imported`
using `package.json` subpath exports,
without saying whose manifest,
and the package's own `package.json:8` opens a `dependencies` block with no `exports` field.
The README names neither `src/main.css` nor `package/css/cli/src/build.unit.test.ts:35`,
which holds the `exports field` arm.

Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must open the dependency manifest and the CLI test to learn whose exports field is meant and which file and test form the contract.

### Issue 5299

Verdict:
`holds`.
Evidence:
`package/test-fixture/css-importing/src/main.css:1` and line 2 import both subpaths,
`package/test-fixture/css-imported/src/index.css:1` already imports `./mixin.css`,
and `package/test-fixture/css-imported/package.json:11` declares the `./mixin.css` key.
The stylesheet holds no comments,
and `package/test-fixture/css-importing/README.md:3` and line 4
do not say the direct import exists to exercise that export key.

Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The direct import is a duplicate with no note explaining its role,
and nobody is misled today,
though a maintainer removing it would drop coverage of the `./mixin.css` key.

### Issue 5300

Verdict:
`holds`.
Evidence:
`package/test-fixture/data-sequence/src/array.0to999.ts:73` opens with
`/* @__NO_SIDE_EFFECTS__ */ export const array0to999: readonly number[] = [`
and line 1074 closes it with `];`;
the file holds no `//region` or `//endregion` markers at all.
Its siblings wrap their bodies:
`package/test-fixture/data-sequence/src/generator.0to999.ts:5`,
`package/test-fixture/data-sequence/src/promises.0to999.ts:5`,
and `package/test-fixture/data-sequence/src/script.ts:5` each open a region.

Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The fixture literal lacks the region markers rule `ST2` asks for,
which is a style and navigation issue that misleads nobody.

### Issue 5301

Verdict:
`no longer holds`.
Evidence:
commit `77fdc269fd421522db65a7819a74dbf6b311119c` rewrote the TSDoc.
`package/test-fixture/data-sequence/src/promises.0to999.ts:17` now reads
`- Every delay starts when this module is evaluated, not when a test first awaits a promise`,
lines 21 and 22 give about 999ms after module evaluation,
and line 64 says `at most the 9ms delay of index 9`,
replacing the false ~499,500ms and ~45ms figures.

Real run:
`met by a run`.
Lost while it stays:
`nothing a user meets`.
The issue's own measurement on the live module met the wrong figures,
and the present documentation now states the eager schedule and its measured times.

### Issue 5302

Verdict:
`holds`.
Evidence:
`package/test-fixture/data-sequence/src/array.0to999.ts:73` still carries
`/* @__NO_SIDE_EFFECTS__ */ export const array0to999: readonly number[] = [`.
The promises const lost the annotation in commit `77fdc269fd421522db65a7819a74dbf6b311119c`
and `package/test-fixture/data-sequence/src/promises.0to999.ts:168` now reads
`export const promises0to999: Promise<number>[] = Array.from(`.

Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The remaining annotation sits on a pure array-literal const where a bundler either ignores it or drops something with no side effects,
so nothing a user meets is wrong.

### Issue 5305

Verdict:
`holds`.
Evidence:
`package/test-fixture/effect-subject-toml-edit/src/cargo/apply-plan.ts:121` promises
`@returns Updated text; identical to content when nothing changed`,
and the module doc at line 4 says comments and unowned keys survive byte-identically.
The function always parses with `parseTomlEdit` at line 142 and re-serializes with `tomlStringify` at line 172,
while `package/toml-edit/core/src/parse-toml-edit.ts:92` through line 101 normalize CRLF to LF,
and the package holds no CRLF test.

Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller with a CRLF manifest receives text whose every line ending changed even when the documented contract promises content-identical output.
