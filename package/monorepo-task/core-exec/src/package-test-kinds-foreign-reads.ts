/**
 Every file outside its package that a TypeScript unit test names in a string literal, judged against what the root
 `BUILD` declares the package reads.

 A test that opens a file of another package by a path built at run time from segments stays invisible to the push
 plan until the file is declared in the root `BUILD`'s `external_inputs_package_<path with / as _>` target, so a change
 of that file starts the test only on a day when something else selects its package. Commit `27c30384e87` changed
 `package/zfs/request-to-openzfs-kernel-device/e2e/prepare-the-ubuntu-guest-install.ts` and left
 `package/mvm/cli`'s recipe pin test red for nine hours, because no declaration named it.

 Reading the text is the rule here, not recording opens: a run that recorded which files every test process opens would
 have to run every test, and would miss what a child process opens. The tokenizer skips comments, template contents and
 regular expression literals, and a string an assertion compares with is left out, by the facts reader beside this one
 (`package-test-kinds-typescript.ts`). A path only named, never opened, stands on {@link FOREIGN_READ_EXEMPTIONS} with
 its reason; an entry that no longer matches any literal a test holds is refused, so the list cannot rot.

 This module imports `node:` builtins and sibling modules only, so the push-checks quick job runs it before any
 dependency is installed, as one part of `package-test-kinds.ts`.

 @module
 */

import { posix, } from 'node:path';

import { anyPathMatches, } from './ci-push-checks-paths.ts';
import {
  rootDeclarationsOf,
  type RootDeclarations,
} from './ci-push-checks-package-tests-declared-inputs.ts';
import { QUICK_CHECK_TEST_FILE_SET, } from './package-test-kinds-quick-checks.ts';
import {
  packageFolderOf,
  testLanguageByName,
} from './package-test-kinds-test-files.ts';
import {
  textsOf,
  type CheckoutTree,
} from './package-test-kinds-tree.ts';
import { readPathLiteralsOf, } from './package-test-kinds-typescript-reads.ts';
import { typeScriptFactsOf, } from './package-test-kinds-typescript.ts';

//region The paths only named, never opened

/**
 One file outside its package that a test names without opening, or one test that only names sample paths, with why no
 declaration is owed for it.

 A path the test opens is never excused here: it is declared in the root `BUILD` instead. An excused test is still
 refused when it gains a literal passed directly to a file-reading call.
 */
export type ForeignReadExemption =
  | {
    /**
     The package folder the test stands in.
     */
    readonly folder: string;
    /**
     The path pattern the test names without opening.
     */
    readonly pattern: string;
    /**
     Why the path needs no declaration.
     */
    readonly reason: string;
  }
  | {
    /**
     The test file that only names sample paths.
     */
    readonly test: string;
    /**
     Why none of its paths needs a declaration.
     */
    readonly reason: string;
  };

/**
 One test that reads much of the repository and stays in the unit suite.
 */
export type WideRepositoryReadTest = {
  /**
   The test file that reads much of the repository.
   */
  readonly test: string;
  /**
   What it reads, as repository-relative paths or descriptions of whole trees.
   */
  readonly reads: readonly string[];
  /**
   Who notices a change to what it reads while no declaration starts the suite for it.
   */
  readonly noticedMeanwhile: string;
};

/**
 Who notices a change to a wide read while no declaration starts the suite for it.
 */
export const WIDE_READ_NOTICED_MEANWHILE = 'each start of the suite and the nightly run, which runs everything';

/**
 The tests that read much of the repository and stay in the suite. Their wide reads are not declared in the root
 `BUILD`, because a declaration of them would start the five-minute suite on almost every push; each start of the suite
 and the nightly run, which runs everything, notice a change to them meanwhile.
 */
export const WIDE_REPOSITORY_READ_TESTS: readonly WideRepositoryReadTest[] = [
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-android-app-selection.unit.test.ts',
    reads: ['package/**/package.json', 'package/**/Cargo.toml'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-catalogue-coverage.unit.test.ts',
    reads: ['package/**/BUILD', 'package/**/Cargo.toml', 'package/**/package.json', 'package/**/tsconfig.json'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-closure-rust-inputs.unit.test.ts',
    reads: ['package/**/package.json', 'package/**/Cargo.toml'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-container-tests.unit.test.ts',
    reads: ['package/**/BUILD', 'package/**/Cargo.toml', 'package/**/package.json', 'package/**/tsconfig.json'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-job-files-as-shared-inputs.unit.test.ts',
    reads: ['package/**/BUILD', 'package/**/Cargo.toml', 'package/**/package.json', 'package/**/tsconfig.json'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-job-program-sample.unit.test.ts',
    reads: ['package/**/BUILD', 'package/**/Cargo.toml', 'package/**/package.json', 'package/**/tsconfig.json'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-linter-kotlin-selection.unit.test.ts',
    reads: ['package/**/BUILD', 'package/**/Cargo.toml', 'package/**/package.json', 'package/**/tsconfig.json'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-oxlint-shared-inputs.unit.test.ts',
    reads: ['package/**/BUILD', 'package/**/Cargo.toml', 'package/**/package.json', 'package/**/tsconfig.json'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-package-tests-import-guard.unit.test.ts',
    reads: ['package/**/BUILD', 'package/**/Cargo.toml', 'package/**/package.json', 'package/**/tsconfig.json'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-package-tests.unit.test.ts',
    reads: ['package/**/BUILD', 'package/**/Cargo.toml', 'package/**/package.json', 'package/**/tsconfig.json'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests.unit.test.ts',
    reads: ['package/**/BUILD', 'package/**/Cargo.toml', 'package/**/package.json', 'package/**/tsconfig.json'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-version-and-changelog-only-changes.unit.test.ts',
    reads: ['package/**/package.json', 'package/**/Cargo.toml'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-what-a-root-build-change-reaches.unit.test.ts',
    reads: ['package/**/BUILD', 'package/**/Cargo.toml', 'package/**/package.json', 'package/**/tsconfig.json'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/every-command-of-the-repository-runs-its-own-source.unit.test.ts',
    reads: ['package/*/*/package.json', 'every file named by their bin and publishConfig.bin fields'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/kotlin-kdoc-reached-by-lint.unit.test.ts',
    reads: ['package/**/BUILD'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/no-mac-or-windows-job-runs-a-sandboxed-pants-step.unit.test.ts',
    reads: ['package/**/BUILD'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/npm-publish-offers-every-public-package.unit.test.ts',
    reads: ['package/*/*/package.json', 'pnpm-workspace.yaml'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/package-build-and-lint-types-declarations.unit.test.ts',
    reads: ['package/**/BUILD'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/package-lifecycle-inventory.unit.test.ts',
    reads: ['package-paused/**/package.json', 'package-deprecated/**/package.json'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/package-declared-dependencies-have-references.unit.test.ts',
    reads: ['package/**/package.json', 'every tracked file under package/'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/package-declared-imports.unit.test.ts',
    reads: ['package/**/package.json', 'every tracked source file under package/'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/package-test-kinds-foreign-reads.unit.test.ts',
    reads: ['BUILD', 'every tracked TypeScript test file'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/pants-goal-target-compatibility.unit.test.ts',
    reads: ['**/BUILD', 'every tracked live file'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/pnpm-filter.unit.test.ts',
    reads: ['package/**/package.json'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/throwaway-repository-git-environment-guard.unit.test.ts',
    reads: ['package/**/*.ts'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/typescript-compiler-callers.unit.test.ts',
    reads: ['every tracked callable file outside doc/, package-deprecated/ and package-paused/'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/workspace-import-built-output-sites.unit.test.ts',
    reads: ['package/**/package.json', 'every tracked source file under package/'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
];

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
];

//endregion The paths only named, never opened

//region What one package declares

/**
 The root `BUILD` file's path.
 */
const ROOT_BUILD_PATH = 'BUILD';

/**
 The target name prefix that declares one package's inputs outside it, with the package path's slashes as underscores.
 */
const EXTERNAL_INPUTS_TARGET_PREFIX = 'external_inputs_';

/**
 Whether one path is outside one package folder.

 @param folder - the package folder

 @param path - a repository-relative path

 @returns whether the path stands outside the folder

 @example
 ```ts
 isOutside({ folder: 'package/a/b', path: 'package/a/c/x.ts' }); // true
 ```
 */
function isOutside({
  folder,
  path,
}: {
  readonly folder: string;
  readonly path: string;
},): boolean {
  return (path !== folder) && (!path.startsWith(`${folder}/`,));
}

/**
 Every pattern that declares a package's reads outside it: its own external inputs, its workspace sources, and the root
 files and tools every test is given.

 @param folder - the package folder

 @param declared - what the root `BUILD` declares

 @returns the patterns, once

 @example
 ```ts
 declaredPatternsOf({ folder: 'package/a/b', declared });
 ```
 */
function declaredPatternsOf({
  folder,
  declared,
}: {
  readonly folder: string;
  readonly declared: RootDeclarations;
},): readonly string[] {
  /**
   The package's part of its target names, its path with slashes as underscores.
   */
  const key = folder.replaceAll(
    '/',
    '_',
  );
  return [
    ...new Set([
      ...(declared.external
        .get(key,)
        ?? []),
      ...(declared.workspaceSources
        .get(key,)
        ?? []),
      ...declared.rootInputs,
      ...declared.toolInputs,
    ],),
  ];
}

/**
 The exact line that declares one read: the path to add, and the target that holds it.

 @param folder - the package folder

 @param path - the file a test reads outside the package

 @returns the line to add to the root `BUILD`

 @example
 ```ts
 declarationLineOf({ folder: 'package/a/b', path: 'package/c/d/x.ts' });
 ```
 */
function declarationLineOf({
  folder,
  path,
}: {
  readonly folder: string;
  readonly path: string;
},): string {
  /**
   The package's part of its target name.
   */
  const key = folder.replaceAll(
    '/',
    '_',
  );
  return `add "${path}", to the sources of files(name="${EXTERNAL_INPUTS_TARGET_PREFIX}${key}", ...) in the root BUILD, creating that target when the package has none`;
}

//endregion What one package declares

//region The check

/**
 Every file outside its package that a TypeScript unit test of this tree names and no declaration covers, one sentence
 for each, naming the test, the file and the exact line to add; and every exemption that no longer matches a literal.

 @param tree - the checkout

 @param exemptions - the paths only named, never opened, each with its reason

 @returns one sentence per finding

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
  /**
   The tracked paths, for telling a named file from a path that stands nowhere.
   */
  const tracked = new Set(tree.paths,);
  /**
   What the root `BUILD` declares, empty when the tree holds none.
   */
  const declared = rootDeclarationsOf({
    rootBuildText: tracked.has(ROOT_BUILD_PATH,)
      ? await tree.textOf(ROOT_BUILD_PATH,)
      : '',
  },);
  /**
   The TypeScript test files of the tree.
   */
  const testFiles = tree.paths
    .filter(function isATestFile(path: string,): boolean {
      return !QUICK_CHECK_TEST_FILE_SET.has(path,)
        && (testLanguageByName(path,) === 'typescript');
    },);
  /**
   The texts of those files.
   */
  const texts = await textsOf({
    tree,
    paths: testFiles,
  },);
  /**
   The exemptions some literal matched, by their index.
   */
  const used = new Set<number>();
  /**
   One finding per test and file.
   */
  const findings = new Set<string>();
  for (const testFile of testFiles) {
    /**
     The package the test stands in, empty outside every package.
     */
    const folder = packageFolderOf(testFile,);
    if (folder === '') continue;
    /**
     The patterns that declare this package's reads outside it.
     */
    const patterns = declaredPatternsOf({
      folder,
      declared,
    },);
    /**
     The text of the test.
     */
    const sourceText = texts.get(testFile,) ?? '';
    /**
     The string literals and identifiers the test holds.
     */
    const facts = typeScriptFactsOf({ sourceText, },);
    /**
     Every literal the test holds outside its package, naming a tracked file.
     */
    const foreign = new Set(facts
      .literals
      .map(function trimmed(literal,) {
        return literal.endsWith('/')
          ? literal.slice(
            0,
            -1,
          )
          : literal;
      },)
      .filter(function isANamedForeignFile(literal,) {
        return literal.startsWith('package/',)
          && isOutside({
            folder,
            path: literal,
          },)
          && tracked.has(literal,);
      },),);
    /**
     Every relative folder the test names, resolved against its own folder when it sits in another package.
     */
    const foreignFolders = new Set<string>();
    for (const literal of facts.literals) {
      if ((!literal.startsWith('./',) && !literal.startsWith('../',)) || !literal.endsWith('/',))
        continue;
      /**
       The folder the relative literal names.
       */
      const resolved = posix.normalize(posix.join(posix.dirname(testFile,), literal,),)
        .replace(/\/$/u, '');
      if (resolved.startsWith('package/',)
        && isOutside({
          folder,
          path: resolved,
        },)
        && tree.paths.some(function isInsideFolder(path: string,): boolean {
          return path.startsWith(`${resolved}/`,);
        },)) foreignFolders.add(resolved,);
    }
    /**
     The exemption that excuses this whole test, when it only names sample paths.
     */
    const testExemptionIndex = exemptions.findIndex(function isForTest(exemption,): boolean {
      return ('test' in exemption) && (exemption.test === testFile);
    },);
    /**
     The wide-read entry that excuses this test's wide reads, when it reads much of the repository.
     */
    const wideTest = WIDE_REPOSITORY_READ_TESTS.find(function isForWideTest(entry,): boolean {
      return entry.test === testFile;
    },);
    /**
     The literals this excused test passes to a file-reading call.
     */
    const readLiterals = (testExemptionIndex === (-1)) && (wideTest === undefined)
      ? new Set<string>()
      : readPathLiteralsOf({ sourceText, },);
    if ((testExemptionIndex !== (-1)) && (foreign.size > 0)) used.add(testExemptionIndex,);
    for (const path of foreign) {
      /**
       Whether an exemption names this read.
       */
      let isExempt = false;
      for (const [index, exemption,] of exemptions.entries()) {
        if (('test' in exemption)
          || (exemption.folder !== folder)
          || (!anyPathMatches({
            path,
            patterns: [exemption.pattern,],
          },))) continue;
        used.add(index,);
        isExempt = true;
        break;
      }
      if (isExempt) continue;
      if (((testExemptionIndex !== (-1)) || (wideTest !== undefined)) && (!readLiterals.has(path,))) continue;
      if (anyPathMatches({
        path,
        patterns,
      },)) continue;
      findings.add(`${testFile} reads ${path} outside ${folder}, which no declaration names; ${declarationLineOf({
        folder,
        path,
      },)}`,);
    }
    for (const readFolder of foreignFolders) {
      if ((testExemptionIndex !== (-1)) || (wideTest !== undefined)) continue;
      /**
       Whether any tracked file under the folder is declared.
       */
      const covered = tree.paths
        .filter(function isUnderFolder(path: string,): boolean {
          return path.startsWith(`${readFolder}/`,);
        },)
        .some(function isDeclared(path: string,): boolean {
          return anyPathMatches({
            path,
            patterns,
          },);
        },);
      if (covered) continue;
      findings.add(`${testFile} reads ${readFolder}/ outside ${folder}, which no declaration names; ${declarationLineOf({
        folder,
        path: `${readFolder}/**`,
      },)}`,);
    }
  }
  /**
   The folders the tree holds a package in, so an exemption for a package the tree has never heard of is not stale.
   */
  const foldersPresent = new Set(testFiles.map(function folderOf(testFile,) {
    return packageFolderOf(testFile,);
  },),);
  /**
   The tests the tree holds, so an exemption for a test the tree has never heard of is not stale.
   */
  const testsPresent = new Set(testFiles,);
  for (const [index, exemption,] of exemptions.entries()) {
    if (used.has(index,)) continue;
    if ('test' in exemption) {
      if (!testsPresent.has(exemption.test,)) continue;
      findings.add(`${exemption.test}: the foreign read exemption for the test no longer holds (${exemption.reason}); remove its entry from FOREIGN_READ_EXEMPTIONS in package-test-kinds-foreign-reads.ts`,);
      continue;
    }
    if (!foldersPresent.has(exemption.folder,)) continue;
    findings.add(`${exemption.folder}: the foreign read exemption for ${exemption.pattern} no longer holds (${exemption.reason}); remove its entry from FOREIGN_READ_EXEMPTIONS in package-test-kinds-foreign-reads.ts`,);
  }
  return [...findings,]
    .toSorted(function byText(
      one: string,
      another: string,
    ): number {
      return one.localeCompare(another,);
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
    console.log('package test kinds: every file outside its package that a unit test names is declared, or excused with its reason',);
    return false;
  }
  console.error(findings.join('\n',),);
  console.error(`package test kinds: ${String(findings.length,)} foreign file read(s) no declaration names`,);
  return true;
}

//endregion The check
