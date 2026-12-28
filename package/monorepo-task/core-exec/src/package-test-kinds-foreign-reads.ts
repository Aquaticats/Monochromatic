/**
 Every file outside its package that a TypeScript unit test or Rust test names, judged against what the root `BUILD`
 and each crate's `BUILD` declare, with the exemptions for paths only named.

 A test that opens a file of another package by a path built at run time from segments stays invisible to the push
 plan until the file is declared for its package, so a change of that file starts the test only on a day when something
 else selects its package. Commit `27c30384e87` changed
 `package/zfs/request-to-openzfs-kernel-device/e2e/prepare-the-ubuntu-guest-install.ts` and left
 `package/mvm/cli`'s recipe pin test red for nine hours, because no declaration named it.

 Reading the text is the rule here, not recording opens: a run that recorded which files every test process opens would
 have to run every test, and would miss what a child process opens. The tokenizer skips comments, template contents and
 regular expression literals, and a string an assertion compares with is left out, by the facts reader beside this one
 (`package-test-kinds-typescript.ts`); the Rust reader is `package-test-kinds-rust.ts`, and its assembled paths are in
 `package-test-kinds-rust-paths.ts`. A path only named, never opened, stands on {@link FOREIGN_READ_EXEMPTIONS} with its
 reason; an entry that no longer matches any literal a test holds is refused, so the list cannot rot.

 This module imports `node:` builtins and sibling modules only, so the push-checks quick job runs it before any
 dependency is installed, as one part of `package-test-kinds.ts`.

 @module
 */

import type { ForeignReadExemption, } from './package-test-kinds-foreign-read-exemption.ts';
import { foreignReadFindingsWith, } from './package-test-kinds-foreign-reads-check.ts';
import type { CheckoutTree, } from './package-test-kinds-tree.ts';

export type { ForeignReadExemption, } from './package-test-kinds-foreign-read-exemption.ts';

//region The paths only named, never opened

/**
 Why a test that only names sample paths needs no declaration for any of them.
 */
const SAMPLE_PATH_REASON = 'hands made-up changes to a selection';

/**
 The paths a test names without opening, each with its reason.

 - `package/container-limit/core` walks every tracked file to hold its ledger of files that start a container, so it
   reads the whole tree whatever changed, and its suite runs on every push; naming each file it reads would declare
   the tree and select nothing new.
 - `package/crate-release/cli` feeds `package/forbidden-strings/cli/src/main.rs` to its program as stand-in Git output,
   in a string a fixture writes, and never opens that file from this checkout.
 - `package/mvm/cli` writes `package/linter/kotlin/gradlew` and `package/music-player/android-app/BUILD` into a
   fixture checkout in `run-commit.unit.test.ts`, and never reads either file from this checkout.
 - `package/pi-plugin/refresh-before-load` passes the driver's refresh path to a stand-in run and never opens it.
 - `package/repository-link/check` writes a stand-in `spawn-claude.ts` into a fixture home and never reads the
   repository's file.
 */
export const FOREIGN_READ_EXEMPTIONS: readonly ForeignReadExemption[] = [
  {
    folder: 'package/container-limit/core',
    pattern: 'package/**',
    reason: 'its ledger test walks every tracked file and its suite runs on every push, so a declaration for each file it reads would select nothing new',
  },
  {
    folder: 'package/crate-release/cli',
    pattern: 'package/forbidden-strings/cli/src/main.rs',
    reason: 'a test feeds it to the program as stand-in Git output in a fixture string and never opens that file from this checkout',
  },
  {
    folder: 'package/mvm/cli',
    pattern: 'package/linter/kotlin/gradlew',
    reason: 'a test writes it into a fixture checkout and never reads it from this checkout',
  },
  {
    folder: 'package/mvm/cli',
    pattern: 'package/music-player/android-app/BUILD',
    reason: 'a test writes it into a fixture checkout and never reads it from this checkout',
  },
  {
    folder: 'package/pi-plugin/refresh-before-load',
    pattern: 'package/pi-shared/subagent-driver/src/refresh-the-built-files-of-the-pi-plugins.ts',
    reason: 'a test compares its resolved path and hands it to a stand-in command and never opens that file from this checkout',
  },
  {
    folder: 'package/repository-link/check',
    pattern: 'package/claude-code-plugin/source/src/cli/spawn-claude.ts',
    reason: 'a test writes a stand-in program at that path in a fixture home and never opens the repository\'s file',
  },
  {
    folder: 'package/git-policy/cli.container-tests',
    pattern: 'package/caught-value/core',
    reason: 'a test materializes a made-up repository layout with this folder and never reads it from this checkout',
  },
  {
    folder: 'package/git-policy/cli.container-tests',
    pattern: 'package/environment/launcher',
    reason: 'a test asserts a generated script does not contain this path and never reads it from this checkout',
  },
  {
    folder: 'package/git-policy/cli.container-tests',
    pattern: 'package/pi-shared/subagent-driver/src',
    reason: 'a test writes a stand-in for the landing command into a made-up checkout and never reads it from this checkout',
  },
  {
    folder: 'package/git-policy/cli.container-tests',
    pattern: 'package/test-harness/core-matrix/src/bin',
    reason: 'a test materializes a made-up repository layout with this folder and never reads it from this checkout',
  },
  {
    folder: 'package/git-policy/cli.container-tests',
    pattern: 'package/test-harness/core-matrix/src/bin/**',
    reason: 'a test writes a stand-in resolver into a made-up repository layout and never reads it from this checkout',
  },
  {
    folder: 'package/git-policy/cli',
    pattern: 'package/config/pnpr',
    reason: 'a test writes this path into a disposable repository and never reads it from this checkout',
  },
  {
    folder: 'package/git-policy/cli',
    pattern: 'package/config/pnpr/config.yaml',
    reason: 'a test writes this path into a disposable repository and never reads it from this checkout',
  },
  {
    folder: 'package/git-policy/cli',
    pattern: 'package/forbidden-strings/cli.fuzz',
    reason: 'a test writes this path into a disposable repository and never reads it from this checkout',
  },
  {
    folder: 'package/git-policy/cli',
    pattern: 'package/test-fixture/toml-edit',
    reason: 'a test writes this path into a disposable repository and never reads it from this checkout',
  },
  {
    folder: 'package/git-policy/cli',
    pattern: 'package/jsonc-edit/core-rust.fuzz/seed/fuzz_depth_envelope/boundary-512',
    reason: 'a test compares this path in an assertion and never opens it from this checkout',
  },
  {
    folder: 'package/git-policy/cli',
    pattern: 'package/git-policy/cli.fuzz/src/configuration.rs',
    reason: 'a test names this path in assertion messages and never opens it from this checkout',
  },
  ...[
    'ci-push-checks-android-app-selection',
    'ci-push-checks-browser-tests',
    'ci-push-checks-closure-rust-inputs',
    'ci-push-checks-guard-inspections',
    'ci-push-checks-lint-exemptions',
    'ci-push-checks-lint-rule-changes',
    'ci-push-checks-plugin-bundles',
    'ci-push-checks-rust-sample',
    'ci-push-checks-windows-firewall',
    'ci-push-checks',
    'crate-release-archive-step',
    'crate-release-helpers',
    'daily-update',
    'forbidden-strings-cli-install-logic',
    'ide-release-archive',
    'merge-group-scope-workflows',
    'music-player-app-packages-tests',
    'music-player-desktop-tests-check',
    'music-player-flatpak-job',
    'music-player-release-detect',
    'music-player-release-plan',
    'music-player-release-public-check',
    'music-player-release-selection',
    'music-player-speed-baseline',
    'music-player-windows-tests-action',
    'product-release-tests-packages',
    'release-build-check-programs',
    'system-monitor-release-archive',
  ].map(function testExemption(name: string,): ForeignReadExemption {
    return {
      test: `package/monorepo-task/core-exec/src/${name}.unit.test.ts`,
      reason: SAMPLE_PATH_REASON,
    };
  },),
  {
    test: 'package/cargo-shadow/cli/src/lean_run_records_tests.rs',
    reason: 'names program paths only in assertion messages and never opens them from this checkout',
  },
  {
    test: 'package/dependency-catalog/core-native/tests/drift.rs',
    reason: 'names fixture manifest paths in memory and never opens them from this checkout',
  },
  {
    test: 'package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_plan_tests.rs',
    reason: 'names the registry configuration path in memory fixture data and never opens it from this checkout',
  },
  {
    test: 'package/duplicate-prose/cli/src/settings_tests.rs',
    reason: 'names sample paths a settings pattern matches and never opens them from this checkout',
  },
  {
    test: 'package/file-enforcer/core-rust/src/kinds_tests.rs',
    reason: 'writes these paths into a fixture tree and never reads them from this checkout',
  },
  {
    test: 'package/linter/monochromatic-lint/src/rust_rule_settings_tests.rs',
    reason: 'names the closure library path in a configuration fixture string and never reads it from this checkout',
  },
];

//endregion The paths only named, never opened

//region The check

/**
 Every file outside its package that a TypeScript unit test or Rust test of this tree names and no declaration covers,
 one sentence for each, naming the test, the file and the exact line to add; and every exemption that no longer matches
 a literal.

 @param tree - the checkout

 @param exemptions - the paths only named, never opened, each with its reason

 @returns one sentence per finding

 @throws Error when a file cannot be read

 @example
 ```ts
 await foreignReadFindingsOf({ tree: await checkoutTreeOf({ root: process.cwd() }) });
 ```
 */
export async function foreignReadFindingsOf({
  tree,
  exemptions = FOREIGN_READ_EXEMPTIONS,
}: {
  readonly tree: CheckoutTree;
  readonly exemptions?: readonly ForeignReadExemption[];
},): Promise<readonly string[]> {
  return await foreignReadFindingsWith({
    tree,
    exemptions,
  },);
}

/**
 Judges the foreign reads of a tree and reports.

 @param tree - the checkout

 @returns whether it refused anything

 @throws Error when a file cannot be read

 @example
 ```ts
 await reportForeignFileReads({ tree: await checkoutTreeOf({ root: process.cwd() }) });
 ```
 */
export async function reportForeignFileReads({ tree, }: { readonly tree: CheckoutTree; },): Promise<boolean> {
  /**
   What the check found.
   */
  const findings = await foreignReadFindingsOf({ tree, },);
  if (findings.length === 0) {
    console.log('package test kinds: every file outside its package that a unit or Rust test names is declared, or excused with its reason',);
    return false;
  }
  console.error(findings.join('\n',),);
  console.error(`package test kinds: ${String(findings.length,)} foreign file read(s) no declaration names`,);
  return true;
}

//endregion The check
