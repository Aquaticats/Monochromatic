/**
 Every file outside its package that a Rust test of this tree names and no declaration covers.

 @module
 */

import { posix, } from 'node:path';

import { anyPathMatches, } from './ci-push-checks-paths.ts';
import type { ForeignReadExemption, } from './package-test-kinds-foreign-read-exemption.ts';
import { declarationLineOf, } from './package-test-kinds-foreign-read-declarations.ts';
import {
  crateFolderOf,
  rustDeclaredPathOf,
  rustDeclaredPatternsOf,
  type RustDeclarations,
} from './package-test-kinds-rust-declarations.ts';
import { rustFactsOf, } from './package-test-kinds-rust.ts';
import {
  rustReadCandidatePathsOf,
  rustReadCandidatesOf,
} from './package-test-kinds-rust-reads.ts';
import {
  isFixtureCrateFile,
  isTestData,
  packageFolderOf,
  testLanguageByName,
} from './package-test-kinds-test-files.ts';
import {
  textsOf,
  type CheckoutTree,
} from './package-test-kinds-tree.ts';
import { WIDE_REPOSITORY_READ_TESTS, } from './package-test-kinds-wide-repository-reads.ts';

//region Shapes

/**
 What the Rust part of the check found.
 */
export type RustForeignReadFindings = {
  /**
   The findings, one per test and foreign path.
   */
  readonly findings: readonly string[];
  /**
   The indexes of the exemptions this part matched.
   */
  readonly usedExemptions: ReadonlySet<number>;
  /**
   The Rust test files the tree holds.
   */
  readonly testsPresent: ReadonlySet<string>;
  /**
   The package folders those tests stand in.
   */
  readonly foldersPresent: ReadonlySet<string>;
};

/**
 The facts of one Rust test file and its crate folder.
 */
type RustTest = {
  /**
   The file's facts.
   */
  readonly facts: ReturnType<typeof rustFactsOf>;
  /**
   The crate's folder, where relative paths from `CARGO_MANIFEST_DIR` start.
   */
  readonly crateFolder: string;
};

//endregion Shapes

//region Reading the Rust tests

/**
 Whether a Rust source may declare a test, so the source is parsed as a test file.

 @param sourceText - the source

 @returns whether its words name a test attribute or macro

 @example
 ```ts
 looksLikeRustTest('#[test] fn a() {}'); // true
 ```
 */
function looksLikeRustTest(sourceText: string,): boolean {
  return sourceText.includes('#[test',)
    || sourceText.includes('#[rstest',)
    || sourceText.includes('#[test_case',)
    || sourceText.includes('#[proptest',)
    || sourceText.includes('#[quickcheck',)
    || sourceText.includes('#[wasm_bindgen_test',)
    || sourceText.includes('proptest!',)
    || sourceText.includes('quickcheck!',);
}

/**
 Every folder that holds a tracked file, from the tracked paths.

 @param paths - the tracked paths

 @returns the folders

 @example
 ```ts
 directoriesOf(['package/a/b/x.ts']);
 ```
 */
function directoriesOf(paths: readonly string[],): ReadonlySet<string> {
  /**
   The folders found so far.
   */
  const folders = new Set<string>();
  for (const path of paths) {
    /**
     The folder under the cursor.
     */
    let at = posix.dirname(path,);
    while ((at !== '.') && (at !== '') && (!folders.has(at,))) {
      folders.add(at,);
      at = posix.dirname(at,);
    }
  }
  return folders;
}

/**
 What one Rust test names outside its package, or nothing when the file is no test.

 @param options - the test file, its package folder, its text and the crate folders

 @returns its facts and crate folder, when it is a test

 @example
 ```ts
 rustTestOf({ testFile, folder, sourceText, crateFolders });
 ```
 */
function rustTestOf({
  testFile,
  folder,
  sourceText,
  crateFolders,
}: {
  readonly testFile: string;
  readonly folder: string;
  readonly sourceText: string;
  readonly crateFolders: ReadonlySet<string>;
},): RustTest | null {
  if (isFixtureCrateFile({
    path: testFile,
    crateFolders: [...crateFolders,],
  },)) return null;
  /**
   The language its name says.
   */
  const byName = testLanguageByName(testFile,);
  if ((byName === 'none') && !looksLikeRustTest(sourceText,)) return null;
  if (byName !== 'rust') {
    if (isTestData(testFile,)) return null;
    /**
     Its facts, whether it declares a test.
     */
    const facts = rustFactsOf({ sourceText, },);
    if (!facts.holdsTests) return null;
    return {
      facts,
      crateFolder: crateFolderOf({
        testFile,
        folder,
        cargoFolders: crateFolders,
      },),
    };
  }
  return {
    facts: rustFactsOf({ sourceText, },),
    crateFolder: crateFolderOf({
      testFile,
      folder,
      cargoFolders: crateFolders,
    },),
  };
}

//endregion Reading the Rust tests

//region The Rust findings

/**
 Every file outside its package that a Rust test names and no declaration covers, and the exemptions it used.

 @param options - the checkout, its tracked paths, declarations and exemptions

 @returns the findings, the used exemptions and the test files and folders present

 @example
 ```ts
 await rustForeignReadFindingsOf({ tree, tracked, rustDeclarations, exemptions: [] });
 ```
 */
export async function rustForeignReadFindingsOf({
  tree,
  tracked,
  rustDeclarations,
  exemptions,
}: {
  readonly tree: CheckoutTree;
  readonly tracked: ReadonlySet<string>;
  readonly rustDeclarations: RustDeclarations;
  readonly exemptions: readonly ForeignReadExemption[];
},): Promise<RustForeignReadFindings> {
  /**
   Every folder holding a tracked file.
   */
  const directories = directoriesOf(tree.paths,);
  /**
   The Rust sources under the packages.
   */
  const rustPaths = tree.paths
    .filter(function isARustSource(path: string,): boolean {
      return path.startsWith('package/',) && path.endsWith('.rs',);
    },);
  /**
   Their texts.
   */
  const rustTexts = await textsOf({
    tree,
    paths: rustPaths,
  },);
  /**
   The crate folders.
   */
  const crateFolders = rustDeclarations.cargoFolders;
  /**
   Every Rust test, with its facts and crate folder.
   */
  const rustTests = new Map<string, RustTest>();
  for (const rustPath of rustPaths) {
    /**
     The Rust test when this file is one.
     */
    const test = rustTestOf({
      testFile: rustPath,
      folder: packageFolderOf(rustPath,),
      sourceText: rustTexts.get(rustPath,) ?? '',
      crateFolders,
    },);
    if (test !== null) rustTests.set(
      rustPath,
      test,
    );
  }
  /**
   The used exemptions, the findings and the test files and folders present.
   */
  const state = {
    used: new Set<number>(),
    findings: new Set<string>(),
    testsPresent: new Set<string>(rustTests.keys(),),
    foldersPresent: new Set<string>(),
  };
  for (const testFile of rustTests.keys()) {
    /**
     The package folder.
     */
     const folder = packageFolderOf(testFile,);
    if (folder === '') continue;
    state.foldersPresent.add(folder,);
  }
  /**
   The crate declarations' patterns, by package and crate folder.
   */
  const rustPatterns = new Map<string, readonly string[]>();
  for (const [testFile, { facts, crateFolder, },] of rustTests) {
    /**
     The package the test stands in.
     */
    const folder = packageFolderOf(testFile,);
    if (folder === '') continue;
    /**
     What tells this crate's patterns from another's.
     */
    const patternKey = `${folder}\u0000${crateFolder}`;
    /**
     The patterns that declare this crate's reads outside it.
     */
    const patterns = rustPatterns.get(patternKey,)
      ?? rustDeclaredPatternsOf({
        declarations: rustDeclarations,
        folder,
        crateFolder,
      },);
    rustPatterns.set(
      patternKey,
      patterns,
    );
    /**
     Every foreign path this test names.
     */
    const candidates = rustReadCandidatesOf({
      testFile,
      folder,
      crateFolder,
      tracked,
      directories,
      facts,
    },);
    /**
     The exemption that excuses this whole test, when it only names sample paths.
     */
    const testExemptionIndex = exemptions.findIndex(function isForTest(exemption,): boolean {
      return ('test' in exemption) && (exemption.test === testFile);
    },);
    /**
     The wide-read entry that excuses this test's wide reads.
     */
    const wideTest = WIDE_REPOSITORY_READ_TESTS.find(function isForWideTest(entry,): boolean {
      return entry.test === testFile;
    },);
    /**
     The paths this excused test passes to a file-reading call.
     */
    const readPaths = (testExemptionIndex === (-1)) && (wideTest === undefined)
      ? new Set<string>()
      : rustReadCandidatePathsOf({
        testFile,
        crateFolder,
        tracked,
        directories,
        compileTimePaths: facts.compileTimePaths,
        sourceText: rustTexts.get(testFile,) ?? '',
      },);
    if ((testExemptionIndex !== (-1)) && (candidates.length > 0)) state.used.add(testExemptionIndex,);
    for (const candidate of candidates) {
      /**
       Whether an exemption names this read.
       */
      let isExempt = false;
      for (const [index, exemption,] of exemptions.entries()) {
        if (('test' in exemption) || (exemption.folder !== folder)) continue;
        /**
         Whether the pattern names the candidate itself.
         */
        const namesCandidate = anyPathMatches({
          path: candidate.path,
          patterns: [exemption.pattern,],
        },);
        /**
         Whether the pattern names a file under a folder candidate.
         */
        const namesFolderFile = candidate.isFolder && tree.paths
          .some(function isUnderFolder(path: string,): boolean {
            return path.startsWith(`${candidate.path}/`,)
              && anyPathMatches({
                path,
                patterns: [exemption.pattern,],
              },);
          },);
        if ((!namesCandidate) && (!namesFolderFile)) continue;
        state.used.add(index,);
        isExempt = true;
        break;
      }
      if (isExempt) continue;
      if (((testExemptionIndex !== (-1)) || (wideTest !== undefined)) && (!readPaths.has(candidate.path,))) continue;
      if (rustDeclaredPathOf({
        declarations: rustDeclarations,
        patterns,
        folder,
        crateFolder,
        candidate: candidate.path,
        isFolder: candidate.isFolder,
      },)) continue;
      state.findings.add(`${testFile} reads ${candidate.path}${candidate.isFolder ? '/' : ''} outside ${folder}, which no declaration names; ${declarationLineOf({
        folder,
        path: candidate.isFolder ? `${candidate.path}/**` : candidate.path,
      },)}`,);
    }
  }
  return {
    findings: [...state.findings,],
    usedExemptions: state.used,
    testsPresent: state.testsPresent,
    foldersPresent: state.foldersPresent,
  };
}

//endregion The Rust findings
