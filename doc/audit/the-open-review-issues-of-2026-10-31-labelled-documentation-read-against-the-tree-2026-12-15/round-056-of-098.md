# Open documentation issues of round 056 of 098, read against `origin/main`

This file is the report of round 056 of 098,
which read 20 open documentation issues
from the 2026-10-31 repository review against the tree at `origin/main` `79495d57c7`.
It is unapproved and non-final,
a Pi run on the project's writer wrote it,
and nobody has checked it.
Nothing in the repository or on GitHub was changed.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 4198

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-eval-module-detection.md:170` reads "## Upstream filing decision",
and after that section `doc/troubleshooting/node-eval-module-detection.md:193` opens a second H2 record,
"## Node 26.12.0 syntax checking treats module-typescript standard input as CommonJS",
which ends at `doc/troubleshooting/node-eval-module-detection.md:223` with
"No upstream issue was filed because the supported syntax-check contract and duplicate reports have not been assessed."
The second incident has no Symptom,
catalogs or harness of its own and sits after the first filing decision.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who reaches the close of the first filing decision is told the upstream question is settled
and does not look for the second incident's unassessed filing question.

### Issue 4199

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-fetch-undici-300-second-timeouts.md:150` still reads
"39 of 39 calls `TypeError: fetch failed` at 300.0 s.",
and `doc/troubleshooting/node-fetch-undici-300-second-timeouts.md:157` still reads
"36 of 36 calls returned in 3.3 s to 82.9 s (`synthetic-effort-probe-3.out`).",
while `doc/troubleshooting/node-fetch-undici-300-second-timeouts.md:165` counts 26 of 39.
The workspace still holds no `synthetic-effort-probe-3.out` file to recount from.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The catalog states a count its cited artifact does not carry and contradicts the 39 totals in the same section.

### Issue 4200

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-fs-glob-mise-path-order.md:62` still cites
"`file-enforcer.config.ts:614-624`" and `:17` says the fix landed in `file-enforcer.config.ts`,
which commit `e7b5130459` deleted;
`:108` and `:110` still count forty-two generated `_.path` entries.
The current generator is `package/file-enforcer/core-rust/src/kind_mise_path_list.rs`,
whose lines 5 to 7 name `.config/mise/conf.d/10-bin.local.toml`
and whose lines 130 and 131 read `found.sort();` and `found.dedup();`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A cited generator path is absent from the tree and the recorded entry count no longer matches the generated file.

### Issue 4201

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-fs-writefile-readonly-effects.md:11` reads "## Source audit",
`:34` reads "## Resolution",
and `:36` to `:39` state only "The calls remain fail-closed" and
"Boundary contracts name `writeFile` or `handle.writeFile` and the exact byte provenance exposed to the boundary."
The document has no Root cause,
Verified workarounds or What does not work heading,
and Resolution gives no runnable patch or tradeoff.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The required section names and headings are wrong,
but the analysis and resolution text are present and nobody is sent to a wrong action.

### Issue 4203

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-fs-writefile-readonly-effects.md:135` still reads
"`[node-fs-promises]: https://github.com/nodejs/node/blob/v26.5.0/lib/internal/fs/promises.js`",
a tag blob URL with no commit or line range,
and `:136` still reads
"`[node-fs-api]: https://nodejs.org/docs/latest-v26.x/api/fs.html#fspromiseswritefilefile-data-options`",
a moving `latest-v26.x` page with an anchor but no text fragment.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Both links resolve but open the top of a long page,
so a reader must search for each cited construct by hand.

### Issue 4204

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-json-error-privacy-canary.md:34` to `:37` name the Node clone at tag `v26.8.2`
and the identity file `<a path under the home folder>`,
but the record still never names the two extract files;
`:39` and `:83` cite `deps/v8/src/json/json-parser.cc:525`
and `deps/v8/src/common/message-template.h:591` and `:597`,
and a search of the record for `http` returns zero matches.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the cited `deps/v8` paths into the named clone opens nothing,
and the record offers no public commit-pinned link to those lines.

### Issue 4205

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-json-error-privacy-canary.md:83` reads
"The templates at `deps/v8/src/common/message-template.h:591` and `:597` make the distinction visible:",
and the fence at `:85` to `:91` prints the two `T(...)` entries back to back,
with no abridgement marker,
omitting the four lines of the two further context templates between them.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader takes the source range to contain only two adjacent templates
where the cited lines hold four entries,
so the excerpt misrepresents the quoted file.

### Issue 4206

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-json-error-privacy-canary.md:132` reads "R8 build,",
`:136` reads "R9 passes all source verification,",
`:137` reads "including the full suite's `unit exit 0` at line 9886.",
and `:139` reads "The complete R5 namespace proof subsequently passes all 26 removals,".
No section in the record defines R8,
R9,
R5 or names the log holding line 9886.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot map the run labels or the bare line number to a kept artifact
and must search for the logs before the verification claims can be checked.

### Issue 4207

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-lookup-in-agent-command-context.md:146` and `:147` still name
"the guard worktree's `mise.lock:832` contains `26.7.0`" and
"the development worktree's owner-modified lock contains `26.8.2` at that line",
while `git ls-tree -r --name-only origin/main` carries no `mise.lock` at all;
`:158` still cites "`mise.toml:479`" and `:162` still quotes
"`const proc = spawn('node', [...nodeArgs, file], { cwd: testFileCwd(file), stdio: 'inherit' })`",
where `mise.toml:418` now holds that line with a trailing `, env`,
and `mise.toml:479` is a different shell body.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The recorded line number points at unrelated text and the cited lock file is absent from the tree.

### Issue 4208

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-package-scope-extensionless-forwarder.md:28` to `:31` still name "a corrected local fixture",
an "extensionless negative control" and an "explicit `.cjs` positive control" with no path,
invocation or output,
and `:35` still names `compositor-headless.cjs`,
which `git grep --line-number compositor-headless origin/main` finds only in this record.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The only named fixture file is absent from the tree and the controls give no runnable command,
so a reader following the record cannot reproduce either result.

### Issue 4209

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-package-scope-extensionless-forwarder.md:7` reads
"Under the frozen repository's `package.json` with `\"type\": \"module\"`,",
with no repo-relative path and no line number;
`:33` to `:35` again name the package scope and harness without a forwarder directory,
and the record cites no repository file at all.
`package.json:56` in today's tree does read `"type": "module"`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The fact is true,
but a reader who wants to check the repository's contribution to the incident
must locate both the manifest and the forwarder's directory without a pointer.

### Issue 4211

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-recursive-directory-symlinks.md:25` still reads
"`RecursiveReadDir::Scan` in `src/node_file.cc:2564` calls `uv_fs_stat` for a symbolic link,".
The issue reports that in the named Node revision line 2564 is the entry-type guard
while `uv_fs_stat` sits at line 2576,
and the record's text is unchanged.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who follows the pointer lands on an `if` with no call in it and must walk down the function to find the statement.

### Issue 4212

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-task-log-filenames.md:6` still names
"`//package/test-harness/core:build` in a log basename after replacing only colons",
`:8` still says "for a path ending in `004-/package/module/test-build.log`",
and `:13` still links the first-handoff evidence.
Replacing colons in the quoted label yields `//package/test-harness/core/build`,
which cannot produce the `/package/module/test-build.log` path in the next sentence.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The paragraph pairs a label from one package with the failure path of another,
so a reader following the recorded encoding example cannot reproduce the failing path.

### Issue 4213

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-task-log-filenames.md:35` still reads
"The public recovery artifact independently retains all 63 Mac command logs with matching byte hashes.",
while the record links only the first-handoff artifact at `:13`,
notes at `:14` that it left the tree on 2026-11-13,
and names no other artifact holding 63 logs.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot tell which artifact carries 63 entries
and must search for it or recount to verify the claim.

### Issue 4214

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-typescript-decorator-stripping.md:28` to `:31` still state
"Node's built-in TypeScript support strips type annotations only;",
"decorators are not erasable syntax",
and "so the loader hands the decorator token to the JavaScript parser unchanged",
with no source path,
line number or quoted excerpt;
the only fence in Root cause,
at `:35` to `:44`,
is the record's own probe file.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The claim the whole record rests on cannot be checked from the record,
so a reader must search the Node source for the transform-mode selection and parser reject themselves.

### Issue 4215

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-typescript-decorator-stripping.md:56` and `:57` still read
"TypeScript `7.0.2`" and "via the workspace's `node_modules/.bin/tsc`.",
while `pnpm-workspace.yaml:209` pins `'typescript': '7.1.0-beta'`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader reproducing the harness with the workspace's `tsc` runs a compiler version the record did not name,
in a record whose conclusion compares that compiler with Node's type stripping.

### Issue 4218

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/npm-targeted-workflow-tasks.md:20` reads
"The authoritative `mise.no-env.toml` never received those definitions.",
`:21` reads "`file-enforcer.config.ts` owns `mise.toml` through `generateMiseToml`,",
`:31` says "The established pack and publish definitions are restored in `mise.no-env.toml`.",
and `:43` names "`npm:module:pack`" with `NPM_MODULE=logger`.
Today `mise.no-env.toml` and `file-enforcer.config.ts` are absent,
no source outside `doc` mentions `generateMiseToml` or `mise.no-env.toml`,
`mise.toml:1905` and `:1909` define `npm:package:pack` and `npm:package:publish`,
and `.github/workflows/npm-publish.yml:39` and `:64` call those names.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the recorded correction would edit two nonexistent files
and restore a task family no workflow invokes.

### Issue 4219

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/oxlint-prefer-readonly-incremental-cache.md:242` still cites
`package/oxlint-plugin/prefer-readonly-parameter-type/src/prefer-readonly-parameter-types.ts:154-181`
for the `Program` visitor,
while that file is 57 lines and returns `createReadonlyRuleVisitor` at line 52;
the visitor's `Program` sits at line 80 of
`package/oxlint-plugin/prefer-readonly-parameter-type/src/prefer-readonly-parameter-types/readonly-rule-visitor.ts`.
At `:610` the record still names `mise run //package/file-enforcer/core:lint:oxlint`,
though `:621` to `:628` now note that the task no longer resolves and that the Rust crate has no Oxlint task;
the stale excerpt and its line range remain.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the quoted path and line range lands on a file too short to hold the visitor,
and the end-to-end command names a retired task.

### Issue 4222

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/oxlint-prefer-readonly-host-intrinsic-evidence.md:185` still reads
"`intrinsicEffect()` rejects every non-package entry without available authority.",
`:209` says "the catalog covers only external packages and host intrinsics;",
and `:212` names `external-evidence.unit.test.ts` as the validator.
No file named `external-evidence` exists in `origin/main`,
no `intrinsicEffect` symbol exists under `package/oxlint-plugin/prefer-readonly-parameter-type`,
and `package/oxlint-plugin/prefer-readonly-parameter-type/src/catalog-free-architecture.unit.test.ts:27`
forbids `'effect-catalog'`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The resolution describes a removed catalog mechanism and names a validator test that cannot be found or run.

### Issue 4233

Verdict:
`holds`.
Evidence:
`package/oxlint-plugin/no-restricted-syntax/src/rule/no-hasownproperty.ts:17` and `:18`
still list `obj.hasOwnProperty('key');` and `Object.prototype.hasOwnProperty.call(obj, 'key');` under `// Bad`,
while `_method-call-ban-rule.ts:77` to `:80` matches only calls whose static member name is in
`methodNames` (`['hasOwnProperty']`),
and the `.call(...)` invocation yields `'call'`.
`package/test-fixture/oxlint-no-restricted-syntax/src/invalid/no-hasownproperty.ts:5`
holds only `obj.hasOwnProperty(key);`,
and no fixture holds `hasOwnProperty.call`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the rule's Bad example expects the guarded `hasOwnProperty.call` form to be flagged
and gets no diagnostic from the rule.
