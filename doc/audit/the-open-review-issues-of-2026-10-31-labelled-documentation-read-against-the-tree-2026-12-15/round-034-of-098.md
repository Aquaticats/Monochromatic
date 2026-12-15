# Round 034 of 098 documentation issues: verdicts and loss classes

This file records the review of 20 open documentation issues from round 034 of 098
against the repository tree at `origin/main` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 3302

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/bun-fetch-streaming.md:9-10` still splits the proper noun between `Node.` and
`js exits in ~4 ms under identical conditions.`,
and lines 86-87 split it between `- Node.` and `js:`.
The issue's comments also name `doc/troubleshooting/bundling.md:141-142`,
which still splits it between `... both Node.` and `js and browser targets:`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The rendered `Node. js` is a wording and layout defect that misleads nobody.

### Issue 3303

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/bun-fetch-streaming.md:19` still reads
`break; // process hangs here -- Bun keeps the HTTP connection alive`,
using a double hyphen as an em-dash substitute in the example comment.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The comment breaks rule `WR2` and misleads nobody.

### Issue 3304

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/bun-fetch-streaming.md:106` still says
`The inference-canary uses an unref'd watchdog timer` with no path,
while the component lives at `package-paused/dev-script/inference-canary/src/canary.ts`,
imports `why-is-node-running` at line 25,
sets `const WATCHDOG_TIMEOUT_SECONDS = 5;` at line 174,
and calls `watchdog.unref();` at line 195.
`README.md:127` links the paused path,
and no package under `package/` imports `why-is-node-running`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader verifying the workaround in the active tree must search for the moved package
and find it under `package-paused`.

### Issue 3306

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/bun-fs-glob-dotfiles.md` still splits the proper noun at nine wraps:
lines 66-67,
72-73,
77-78,
80-81,
83-84,
87-88,
95-96,
178-179,
and 225-226.
For example,
lines 66-67 split it between `Node.` and `js fs.glob has no dot option either,`,
and lines 95-96 split it between `... only stabilised in Node.` and `js v22.17.0 (June 2025):`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The wrapped proper noun renders as `Node. js`,
a wording and layout defect that misleads nobody.

### Issue 3307

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/bun-fs-glob-dotfiles.md:124-126` still creates its fixture under `/tmp`.
Line 124 reads `await mkdir('/tmp/dotfile-test', { recursive: true, },);`,
and lines 125-126 write `visible` and `.hidden` under `/tmp/dotfile-test`.
The kept upstream draft at lines 306-307 repeats `await mkdir('/tmp/dotfile-test', { recursive: true, },);`
and `await writeFile('/tmp/dotfile-test/.hidden', '',);`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The example breaks rule `XTD` but produces no wrong result or lost work when copied.

### Issue 3308

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/bun-test.md:126` and line 269 both still read
`mise run test -- package/module/es/src/function.tryCatch.unit.test.ts`,
and `package/module` does not exist in the tree;
only `package-paused/module` remains,
without that test file.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Following the documented command fails with a file-not-found error
because the cited test path does not exist.

### Issue 3309

Verdict:
`holds`.
Evidence:
`package/zip-writer/core/README.md:42` still reads `pnpm add @monochromatic-dev/zip-writer-core`,
while `package/zip-writer/core/package.json:4` still declares `"private": true,`
and holds no `publishConfig`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
An outside consumer following the install instruction runs a command that cannot fetch the private unpublished package.

### Issue 3311

Verdict:
`holds`.
Evidence:
`package/zip-writer/core/README.md:77-78` still says
`DOS modification timestamps (1980 epoch,` and `second granularity,`,
while `package/zip-writer/core/src/dos-time.ts:104` defines `const DOS_TIME_SECOND_SHIFT = 1;`,
and line 175 shifts seconds right by it,
giving two-second resolution.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader relying on one-second granularity gets odd seconds truncated by the encoder.

### Issue 3316

Verdict:
`holds`.
Evidence:
`package/oxlint-plugin/no-restricted-syntax/src/rule/no-array-callback-reference.arity.ts:237`
still documents `@param seen - Variables already visited while resolving aliases`.
Lines 267 and 270-273 still test `seen.has(variable,)` and build `seenWithVariable` without passing it anywhere,
and line 385 creates the fresh `const seen = new Set<Variable>();`.
`isKnownUnaryDefinition` at lines 202-228 only inspects functions and declarator initializers,
so no alias resolution path exists.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The dead guard and its comments describe machinery no code path runs
and change no diagnostic output.

### Issue 3318

Verdict:
`holds`.
Evidence:
`package/oxlint-plugin/prefer-readonly-parameter-type/README.md:514-516` still says
`package/config/oxlint/src/overrides.ts` disables only the rule for
`package/oxlint-plugin/prefer-readonly-parameter-type/**`,
while `package/config/oxlint/src/overrides.ts:329` ships `'**/oxlint-plugin/prefer-readonly-parameter-type/**'`,
and line 206 disables the same rule for test files outside that section's scope.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The quoted glob does not occur in `overrides.ts`,
so a reader comparing them must search for the shipped pattern;
the exemption's substance matches.

### Issue 3321

Verdict:
`holds`.
Evidence:
`package/syllable-break-demo/app/README.md:63` still reads
`agent-browser open file://$PWD/packages/webapp-productivity/syllable-break-demo/dist/final/index.html`,
and `package/wc/app/README.md:267` (named in the issue's comments) still reads
`agent-browser open file://$PWD/packages/webapp-productivity/wc/dist/final/index.html`.
The tree holds `package/syllable-break-demo/app` and `package/wc/app`,
with no `packages/` directory.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The command opens a path that does not exist.

### Issue 3329

Verdict:
`holds`.
Evidence:
`package/crate-release/cli/README.md:861` still says
``Add `--asset-template '{crate}-{version}-sha256sums.txt'` to require the checksums file as well.``,
while `package/crate-release/cli/src/wait-options.ts:242` still assigns
`assetTemplates: (assetTemplates.length === 0 ? defaultAssetTemplates : assetTemplates)`,
so any supplied template replaces both default templates rather than adding to them.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Following the sentence passes only the checksums template
and silently drops verification of the two tarballs.

### Issue 3335

Verdict:
`holds`.
Evidence:
`package/backup-path/cli/README.md:29` still reads
`node node_modules/@monochromatic-dev/backup-path-cli/dist/final/node/index.js ./some/file-or-dir`,
while `package/backup-path/cli/package.json` names `dist/final/node/index.mjs` at lines 6,
8,
and 11,
and `package/config/rolldown/src/index.node.ts:143` sets `entryFileNames: '[name].mjs',`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The documented node command fails with a module-not-found error
because the build emits `index.mjs`.

### Issue 3336

Verdict:
`holds`.
Evidence:
`package/fy/cli/README.md:53` still says `walks up from CWD looking for a package.json with workspaces`,
while `package/fy/cli/src/resolve.ts:197` calls `findRootCached({ marker: MISE_MONOREPO, },);`,
and `package/fs-path/core/src/root-marker.ts:101` reads `${dir}/mise.toml`
for the marker defined at line 117.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user expecting workspace-based discovery outside a mise monorepo relies on behavior the resolver does not have.

### Issue 3340

Verdict:
`holds`.
Evidence:
`doc/planning/generic-category-elimination.md:3-5` still reads `Status:`,
`grilling in progress (started 2026-10-29),`,
and `executing per category as each category's mapping settles.`
`doc/planning/generic-category-elimination.md:536-538` still heads `## Next action`
and says `Every category's mapping is settled.`,
followed by a queue whose first item still says the `cli` batch is
`staged in the main worktree index` at lines 542-543.
The tree holds none of the eleven eliminated categories under `package/`:
`cli`,
`module`,
`shim`,
`stub`,
`build-tool`,
`dev-script`,
`desktop-app`,
`desktop-daemon`,
`rust-module`,
`webapp-productivity`,
and `git` are all absent.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Following the Next action would try to commit a staged batch that already landed
and run commands against moved paths.

### Issue 3346

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/README.md:435` still says
`A literal under eight bytes is word-boundary gated at each end whose neighbouring byte is an ASCII word byte,`,
while `package/forbidden-strings/cli/src/rule/frx/escape.rs:130-131` gates on
`bytes.first()` and `bytes.last()` being word bytes,
the literal's own edge bytes.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The text describes a compile-time condition on bytes outside the literal
that the code does not test,
misleading a reader about when the boundaries are added.

### Issue 3349

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/bin/evidence-guard-comparison.ts:199` still promises
`@throws ScannerVerificationError when a main module differs by more than the test registration`,
while line 303 in that branch throws `new Error(...)` (a plain Error);
line 228 shows `ScannerVerificationError` is imported and used for other cases.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The inaccurate TSDoc changes no runtime behavior,
and the only caller (`bin/verify-evidence.ts:4`) documents plain Error
and does not catch by class.

### Issue 3354

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/PERF.md:1283` still says ``Live in `src/rule/engine.rs`.``,
and lines 1300-1303 cite `src/rule/shards.rs::try_compile_combined`
and `src/rule/shards.rs::build_residual_shards`,
but `src/rule/` holds only `frx.rs` and `frx/`.
Line 1468 still says `The scanner uses [resharp][resharp] for regex matching.`,
while `package/forbidden-strings/cli/Cargo.toml:77` depends on `forbidden-regex`
and no dependency named `resharp` exists.
Lines 1696-1698 still list `src/scan.rs` and call `src/main.rs` a five-line wrapper,
while `src/scan.rs` is absent and `src/main.rs` has 101 lines.
`MIN_PREFIX_LEN` and `GREEDY_COMBINE_THRESHOLD` (lines 1110 and 1311) match nothing in `src` case-insensitively.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The re-bench trigger watches paths that do not exist
and the architecture text misstates the engine and module layout,
so a maintainer following it misses hot-path changes and trusts wrong facts.

### Issue 3355

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/PERF.md:416` still reads
`- main.rs::read_with_binary_check caps per-file scan at 8 KiB for`,
while the function is defined at `package/forbidden-strings/cli/src/lib.rs:594` as
`pub(crate) fn read_with_binary_check(path: &str) -> Result<Vec<u8>, std::io::Error> {`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader looking for the function in `main.rs` must search and find it in `src/lib.rs`;
no instruction or output is wrong.

### Issue 3356

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/PERF.md:236` still says ``See `Cargo.toml:49-97` for the full rationale.``,
and line 1611 repeats ``see `Cargo.toml:49-97`.``,
while the release-profile rationale now sits at `package/forbidden-strings/cli/Cargo.toml:108-146`
and the profile keys at lines 147-153;
lines 49-97 hold dependency and fuzzing comments instead.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The pinned range points at unrelated dependency comments,
so the reader must search for the rationale;
the document still explains it elsewhere.
