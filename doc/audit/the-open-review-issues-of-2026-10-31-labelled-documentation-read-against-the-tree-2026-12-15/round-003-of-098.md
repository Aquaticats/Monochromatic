# Round 003 of 098 documentation issues with verdicts and classes

This file records the verdicts of a read of the open `documentation` issues
of round 003 of 098 against the tree at `origin/main` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- `holds`:
  19
- `no longer holds`:
  0
- `cannot tell`:
  1

## Entries

### Issue 1915

Verdict:
`holds`.
Evidence:
the comment on this issue,
re-checked at `6ad29d302d`,
records that the config files name no release binary,
yet `doc/decision/cargo-build-dir-host-cache.md:239` still reads:
"- `cli-git.config.ts` names `./package/forbidden-strings/cli/target/release/forbidden-strings`."
Line 244 still reads:
"- `file-enforcer.config.ts` names the same binary,".
Commit `72473e2fd5` added the rename and deletion notes at lines 240 to 243 and 246 to 248,
so the filename note now exists,
but `monochromatic-git-policy-cli.config.jsonc:23` says the scanner is linked into the wrapper,
so "the incumbent's `executable` option has no counterpart".
No current config names that release binary.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document tells a reader the removed config files name the release binary,
so following it to find that setting points at a path and option that are not there.

### Issue 1916

Verdict:
`holds`.
Evidence:
`doc/decision/file-enforcer-fuzzing.md:54` still reads:
"- `src/fuzz-budget.ts` resolves the run plan from `FILE_ENFORCER_FUZZ_BUDGET_MS`."
No note stands beside it,
and no file exists at that path today:
`package/file-enforcer/core` was deleted on 2026-10-31 in `e7b5130459`,
and at its deletion tree the file was:
`package/file-enforcer/core/src/fuzz-budget-fixture.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited source path no longer exists,
so a reader following the record to the fuzz budget code finds no file.

### Issue 1918

Verdict:
`holds`.
Evidence:
`doc/decision/artifact-stores-the-block-pairing.md:26` still reads:
"and `pass-entry.ts` calls `discardSliceCache` after the artifact write,".
Line 42 still reads:
"with the reasoning written into `artifact-v2-read.ts`:".
`artifact-v2-read.ts` no longer exists in the tree;
the reasoning now stands at:
`package/translation-repair/artifact/src/corpus-run/artifact-two-lane-read.ts:179`,
as the comment:
`// ABSENT AND EMPTY ARE DIFFERENT ANSWERS.`.
The discard call now stands at:
`package/translation-repair/corpus-pass/src/corpus-run/pass-entry-caches.ts:143`,
as:
`await discardSliceCache({ dir, },);`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
`artifact-v2-read.ts` is not in the tree and `pass-entry.ts` no longer makes the cited call,
so a reader following either pointer reaches a path that is not there.

### Issue 1919

Verdict:
`holds`.
Evidence:
`doc/decision/translation-repair-provider-free-layer-teardown-2026-09-16.md:53`
still reads "`fidelity-reference-barrel.ts`,"
and line 54 reads "stays because the reviewed fidelity references it exports are read by the judge fidelity probe)."
No file named `fidelity-reference-barrel.ts` exists in the tree;
commit `4bd1aea8d5` deleted:
`package/module/translation-repair/src/fidelity-reference-barrel.ts`,
and moved the other `fidelity-reference-*.ts` files to:
`package/translation-repair/probe/src/`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record names a barrel file that no longer exists,
so a reader looking for the kept production file finds no path.

### Issue 1920

Verdict:
`holds`.
Evidence:
`package/const/core/README.md:14` still reads "The package is source-only.",
line 15 still reads "The `.` entry point resolves to `./src/index.ts`,"
and lines 195 to 198 still read "The package has no build step;"
and "and skipping the build keeps the workspace install fast.".
`package/const/core/package.json:12` reads:
`"default": "./dist/final/neutral/index.mjs"`,
`package/const/core/mise.toml:39` reads:
`description = "Build the neutral bundle, then run unit tests against the built dist"`,
and `package/const/core/src/ascii.unit.test.ts:17` imports:
`} from '../dist/final/neutral/index.mjs';`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A contributor who follows the README skips the required build and imports an entry point the manifest does not resolve,
so the documented build and import fail.

### Issue 1921

Verdict:
`holds`.
Evidence:
`package/const/core/src/time.ts:72` still reads:
"Days in a non-leap calendar year.
Use the average 365.25 only when leap-year accuracy matters;
for typical UI display 365 is the conventional choice.".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who uses 365.25 as the calendar-year average as the doc says
gets a mean year that is wrong for Gregorian calendar math.

### Issue 1922

Verdict:
`holds`.
Evidence:
`package/const/core/README.md:127` still reads "`1 / 3`."
under `THIRD`,
while `package/const/core/src/fraction.ts:57` reads:
`export const THIRD: number = 1 / (1 + 2);`,
and its module doc at lines 4 to 6 says inline magic numbers outside -2..2 are banned.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who trusts the README formula over the code would edit `THIRD` to a literal the linter bans,
so following the document gives a wrong result.

### Issue 1925

Verdict:
`cannot tell`.
Evidence:
the four old paths named in this issue are absent from `origin/main`:
`package/module/test/src/caught-value-stack.unit.test.ts`,
`package/module/test/src/caught-value-text.unit.test.ts`,
`package/desktop-app/electron-counter/src/main.ts`,
and `package/desktop-app/file-manager-electron/src/main.ts`.
The renamed paths exist;
at them:
`package/test-harness/core/src/caught-value-stack.unit.test.ts:13`:
`import { caughtValueStack, } from '@monochromatic-dev/caught-value-core';`,
`package/test-harness/core/src/caught-value-text.unit.test.ts:13`:
`import { caughtValueText, } from '@monochromatic-dev/caught-value-core';`,
and `package/file-manager/variant-electron/src/main.ts:27`:
`import { tagged, } from '@monochromatic-dev/logger-core';`,
while `package/electron-infra/app-counter/src/main.ts:20` to `22` now use `/ts` subpaths.
What is missing is the current body of issue #1652:
`doc/audit/issue-triage-2026-10-20.evidence.jsonl:949` records the old list,
and this brief forbids reading #1652 with `gh` because issue 1925 has no comments.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
If issue #1652 still lists the old paths,
a fixer misses the two remaining bare imports in the renamed test files and the one in `variant-electron`,
so the repair is incomplete.

### Issue 1928

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-typescript-error-class-fields.md:123` still reads:
"The maintained [built error regression](../../package/pi-plugin/auto-mode/src/native-policy-slot-error.unit.test.ts)";
line 124 was changed to "also checked constructor arity,"
and lines 127 to 130 say the file was removed on 2026-10-19 in `7ac15b19b4`,
but the link target remains absent:
`package/pi-plugin/auto-mode/src/native-policy-slot-error.unit.test.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The link still targets a path that is not in the tree,
so a reader who clicks it gets a missing-file response.

### Issue 1929

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/bazzite-desktop-input-stalls.md:1394`,
`:1399`,
and `:1401` each hold a bare "-",
with the next links at column 0 on lines 1395,
1400,
and 1402.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Three bare list markers break the list layout,
and the text they orphan is still readable,
so nobody is misled.

### Issue 1930

Verdict:
`holds`.
Evidence:
all 16 branch-pinned links remain in the cited files:
`doc/runbook/firefox-esr-nightly-fedora-atomic.md:43`,
`doc/troubleshooting/acm-list-certificates-key-type-default.md:91`,
`doc/troubleshooting/acm-list-certificates-key-type-default.md:402`,
`doc/troubleshooting/android-17-fold-emulator-ime-probe.md:768`,
`doc/troubleshooting/bazzite-desktop-input-stalls.md:1395`,
`doc/troubleshooting/bazzite-desktop-input-stalls.md:1405`,
`doc/troubleshooting/coolify-librechat-meilisearch-database-version-mismatch.md:247`,
`doc/troubleshooting/coolify-librechat-vectordb-exited-duplicate-cards.md:624`,
`doc/troubleshooting/electron-ipc-renderer-send-effects.md:210`,
`doc/troubleshooting/github-actions-dispatch-choice-validation.md:75`,
`doc/troubleshooting/intellij-linux-cjk-font-fallback.md:633`,
`doc/troubleshooting/njalla-dns-api-jsonrpc-shape.md:369`,
`doc/troubleshooting/pi-sdk-staging.md:209`,
`doc/troubleshooting/pi-sdk-staging.md:4818`,
`doc/troubleshooting/typescript.md:734`,
and `doc/troubleshooting/typescript.md:736`;
line 1395 reads:
"[Upstream `perf-record(1)` source documentation](https://github.com/torvalds/linux/blob/master/tools/perf/Documentation/perf-record.txt)".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Branch-pinned links can point at changed files or return no page,
as the `perf-record` link does,
so a reader following them gets the wrong source or a missing path.

### Issue 1931

Verdict:
`holds`.
Evidence:
commit `b9bd97fb4a` added move notes to four of the five sampled sites,
but `doc/decision/mutation-testing.md:103` still reads:
"Mutation testing is opt-in through `mise run //package/file-enforcer/core:test:mutation`."
No note stands beside it,
and `package/file-enforcer/core` does not exist today:
`origin/main:package/file-enforcer` holds only `cli` and `core-rust`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who runs the cited `mise` task gets a no-such-task error
because the package directory it names is absent.

### Issue 1935

Verdict:
`holds`.
Evidence:
`package/numeric-format/core/src/tracked-duration.unit.test.ts:14` reads:
`const SECONDS_PER_MINUTE = 60;`,
and line 19 reads:
`const SECONDS_PER_YEAR = 365 * SECONDS_PER_DAY;`,
with no independence rationale in the file,
while `package/numeric-format/core/src/index.ts:5` to `7` says:
"The package mirrors the shape of `@monochromatic-dev/const-core`"
"and consumes its constants instead of redefining ratios locally.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The test duplicates ratio values without saying why,
which breaks a stated package convention but changes no result a user receives today.

### Issue 1936

Verdict:
`holds`.
Evidence:
`package/numeric-format/core/README.md:223` still reads:
"That formatter (`formatBytes`) belongs in this package alongside `formatDuration` once it lands;".
Meanwhile `package/numeric-format/core/src/byte.ts:40` reads:
`export function formatBytes(bytes: number,): string {`,
`package/numeric-format/core/src/index.ts:21` reads:
`export { formatBytes, } from './byte.ts';`,
and the README's own exports list at line 27 names `formatBytes`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer who reads the README as saying `formatBytes` has not landed may avoid or reimplement an exported formatter,
so the document gives a wrong result about the package's API.

### Issue 1941

Verdict:
`holds`.
Evidence:
`package/dependency-catalog/cli-cube/src/catalog.ts:75` to `91` is the TSDoc for `decodeAlias`,
with `@param`,
`@returns`,
and `@example` but no `@throws`;
line 129 reads:
`throw new InvalidCatalogAliasError({`.
`package/open-code-review-issue/cli/src/publisher.ts:50` to `71` is the TSDoc for `publishIssues`,
with no `@throws`;
line 93 reads:
`throw new PublicationInterruptedError({`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The TSDoc omissions break rule `PP4` without stating anything false,
and no run in the issue's evidence met an unexpected throw.

### Issue 1942

Verdict:
`holds`.
Evidence:
`package/mcp/stdio/src/transport-queue.ts:381` reads:
`async idle(): Promise<void> {` with no TSDoc block above it,
and line 395 reads:
`throw error;`.
`package/test-harness/core/src/execution-node.ts:323` reads:
`current(): SandboxOwner | typeof NO_SANDBOX_OWNER {` with no TSDoc block above it,
and line 342 reads:
`throw new SandboxOwnershipError('A sandbox attempt must run inside an observed test execution.',);`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The undocumented helpers break the documentation rule without giving a reader a wrong instruction,
and no run in the evidence met a failure from the missing blocks.

### Issue 1944

Verdict:
`holds`.
Evidence:
`doc/philosophy/vm-dev-environment.md:195` to `201` still lists under the First-login provisioner:
"mise toolchains,"
"dotfiles,"
"ghostty,"
and "librewolf;".
Line 291 reads "ghostty moves from Phase 2 (first-login) to Phase 1 (image),"
and line 324 reads "so the Containerfile adds the [LibreWolf RPM repo][librewolf-repo] at build time.".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows the layer table places ghostty and librewolf in the first-login provisioner
while the later sections put both in the image,
so the provisioning instruction is wrong.

### Issue 1946

Verdict:
`holds`.
Evidence:
`doc/philosophy/tool-choices.md:22` still reads:
"See `TROUBLESHOOTING.vlt-jsr.md` for the full investigation."
Line 26 still reads "See `TROUBLESHOOTING.jsr.md`.";
no root `TROUBLESHOOTING.*` files exist,
and the files are now at:
`doc/troubleshooting/vlt-jsr.md` and `doc/troubleshooting/jsr.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Both cited paths are absent from the repository root,
so a reader following the references finds no file.

### Issue 1947

Verdict:
`holds`.
Evidence:
`doc/philosophy/tool-choices.md:142` still reads:
"The classic JavaScript-based compiler survives only as `@typescript/typescript6`",
and line 146 still reads:
"e.g. `@stryker-mutator/typescript-checker` in the mutation-test package.".
`pnpm-lock.yaml` has zero occurrences of `stryker` and zero of `typescript6`,
`pnpm-workspace.yaml:209` has `'typescript': '7.1.0-beta'`,
and `package/mutation-test/cli/package.json` depends on `yuku-ast` and `yuku-parser`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The lockfile has no Stryker or typescript6 entry and the mutation tester uses yuku,
so a reader following the passage looks for tools and a package that are not there.

### Issue 1948

Verdict:
`holds`.
Evidence:
`doc/philosophy/tool-choices.md:59` holds the heading:
`## Editor: VSCode/VSCodium/Neovide > WebStorm`,
line 60 is blank,
and line 61 is `## Linting and formatting`;
`doc/philosophy/README.md:22` to `24` promises that this doc holds the "Rationale for HTTP framework,"
"editor,".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who comes for the editor rationale that the index promises must search other records and still find none,
so the empty section costs time.
