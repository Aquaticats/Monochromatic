/**
 Every file outside its package that a TypeScript unit test or Rust test names and no declaration covers.

 This module imports `node:` builtins and sibling modules only, so the push-checks quick job runs it before any
 dependency is installed, as one part of `package-test-kinds.ts`.

 @module
 */

import { posix, } from 'node:path';

import { anyPathMatches, } from './ci-push-checks-paths.ts';
import {
  rootDeclarationsOf,
} from './ci-push-checks-package-tests-declared-inputs.ts';
import type { ForeignReadExemption, } from './package-test-kinds-foreign-read-exemption.ts';
import {
  declarationLineOf,
  declaredPatternsOf,
  isOutside,
} from './package-test-kinds-foreign-read-declarations.ts';
import { QUICK_CHECK_TEST_FILE_SET, } from './package-test-kinds-quick-checks.ts';
import { rustDeclarationsOf, } from './package-test-kinds-rust-declarations.ts';
import { rustForeignReadFindingsOf, } from './package-test-kinds-rust-findings.ts';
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
import { WIDE_REPOSITORY_READ_TESTS, } from './package-test-kinds-wide-repository-reads.ts';

/**
 The root `BUILD` file's path.
 */
const ROOT_BUILD_PATH = 'BUILD';

//region The check

/**
 Every file outside its package that a TypeScript unit test or Rust test of this tree names and no declaration covers,
 one sentence for each, naming the test, the file and the exact line to add; and every exemption that no longer matches
 a literal.

 @param tree - the checkout

 @param exemptions - the paths only named, never opened, each with its reason

 @returns one sentence per finding

 @example
 ```ts
 await foreignReadFindingsWith({ tree: await checkoutTreeOf({ root: process.cwd() }), exemptions: [] });
 ```
 */
export async function foreignReadFindingsWith({
  tree,
  exemptions,
}: {
  readonly tree: CheckoutTree;
  readonly exemptions: readonly ForeignReadExemption[];
},): Promise<readonly string[]> {
  /**
   The tracked paths, for telling a named file from a path that stands nowhere.
   */
  const tracked = new Set(tree.paths,);
  /**
   The root `BUILD` file's text, empty when the tree holds none.
   */
  const rootBuildText = tracked.has(ROOT_BUILD_PATH,)
    ? await tree.textOf(ROOT_BUILD_PATH,)
    : '';
  /**
   What the root `BUILD` declares, empty when the tree holds none.
   */
  const declared = rootDeclarationsOf({ rootBuildText, },);
  /**
   What the crates' `BUILD` files declare, empty when a planted tree holds none.
   */
  const rustDeclarations = await rustDeclarationsOf({
    tree,
    rootBuildText,
    declared,
  },);
  /**
   The TypeScript test files of the tree.
   */
  const testFiles = tree.paths
    .filter(function isATestFile(path: string,): boolean {
      if (QUICK_CHECK_TEST_FILE_SET.has(path,)) return false;
      return testLanguageByName(path,) === 'typescript';
    },);
  /**
   The texts of those TypeScript files.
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
      if ((!literal.startsWith('./',)) && (!literal.startsWith('../',))) continue;
      if (!literal.endsWith('/',)) continue;
      /**
       The folder the relative literal names.
       */
      const normalized = posix.normalize(
        posix.join(
          posix.dirname(testFile,),
          literal,
        ),
      );
      /**
       The folder the relative literal names, without a trailing slash.
       */
      const resolved = normalized.endsWith('/')
        ? normalized.slice(
          0,
          -1,
        )
        : normalized;
      if (resolved.startsWith('package/',)
        && isOutside({
          folder,
          path: resolved,
        },)
        && tree.paths
          .some(function isInsideFolder(path: string,): boolean {
            return path.startsWith(`${resolved}/`,);
          },)) {
        foreignFolders.add(resolved,);
      }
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
   What the Rust tests find.
   */
  const rust = await rustForeignReadFindingsOf({
    tree,
    tracked,
    rustDeclarations,
    exemptions,
  },);
  for (const index of rust.usedExemptions) used.add(index,);
  for (const finding of rust.findings) findings.add(finding,);
  /**
   The folders the tree holds a package in, so an exemption for a package the tree has never heard of is not stale.
   */
  const foldersPresent = new Set([
    ...testFiles,
    ...rust.testsPresent,
  ].map(function folderOf(testFile,) {
    return packageFolderOf(testFile,);
  },),);
  for (const folder of rust.foldersPresent) foldersPresent.add(folder,);
  /**
   The tests the tree holds, so an exemption for a test the tree has never heard of is not stale.
   */
  const testsPresent = new Set([
    ...testFiles,
    ...rust.testsPresent,
  ],);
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

//endregion The check
