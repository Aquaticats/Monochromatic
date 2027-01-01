import assert from 'node:assert/strict';
import test, { afterEach, } from 'node:test';

import {
  declaredMethodsOfMapping,
  missingRowSources,
  namedPairsOfBuiltProfile,
  ROW_SOURCES,
  rowProfileSamples,
} from './verify-built-baseline-profile.ts';

/**
 Where this file says how many tests it ran, under the symbol the preload of the unit test runner reads
 (`package/test-harness/core/src/refuse-a-test-file-that-ran-no-test.ts`), which fails a file that says nothing.
 */
const TESTS_RUN_OUTSIDE_THE_HARNESS: unique symbol = Symbol.for(
  'number of tests a script ran with no shared harness, read as it exits',
);

/**
 `globalThis` with the count the preload reads.
 */
const registry = globalThis as typeof globalThis & { [TESTS_RUN_OUTSIDE_THE_HARNESS]?: number; };

afterEach(function countTheTest() {
  registry[TESTS_RUN_OUTSIDE_THE_HARNESS] = (registry[TESTS_RUN_OUTSIDE_THE_HARNESS] ?? 0) + 1;
},);

/**
 Made-up boundary input for the mapping reader, not a capture of a real mapping file; the real mapping is exercised by
 the `verifyReleaseBaselineProfile` build task.
 */
const BOUNDARY_MAPPING = [
  'dev.monochromatic.musicplayer.generated.SongRowKt -> aaa:',
  '    1:2:void SongRow():10:10 -> x',
  'dev.monochromatic.musicplayer.FolderNameListKt -> bbb:',
  '    1:2:void folderNameLine():20:20 -> y',
  'dev.monochromatic.musicplayer.SearchPageKt -> ccc:',
  '    1:2:void searchResultRow():30:30 -> z',
].join('\n',);

/**
 Made-up boundary input for the profile reader, not a capture of a real profile; the real profile is read by the build
 task.
 */
const BOUNDARY_PROFILE = [
  'HSPLaaa;->x()V',
  'HSPLbbb;->y()V',
  'HSPLccc;->z()V',
].join('\n',);

test('reads obfuscated class and method pairs from a built profile', () => {
  assert.deepEqual([...namedPairsOfBuiltProfile(BOUNDARY_PROFILE,),], ['aaa|x', 'bbb|y', 'ccc|z',],);
});

test('declares the original method of each mapping pair and ignores inline frames', () => {
  const declared = declaredMethodsOfMapping(BOUNDARY_MAPPING,);
  assert.deepEqual(declared.get('aaa|x',), {
    className: 'dev.monochromatic.musicplayer.generated.SongRowKt',
    methodName: 'SongRow',
  },);
});

test('names every row source when all three declared classes are in the profile', () => {
  assert.deepEqual(missingRowSources(BOUNDARY_PROFILE, BOUNDARY_MAPPING,), [],);
  assert.equal(rowProfileSamples(BOUNDARY_PROFILE, BOUNDARY_MAPPING,).length, ROW_SOURCES.length,);
});

test('reports a row source whose declared class the profile lacks', () => {
  assert.deepEqual(missingRowSources('HSPLaaa;->x()V', BOUNDARY_MAPPING,), [
    'FolderNameList.kt',
    'SearchPage.kt',
  ],);
});

/**
 Made-up boundary input where the track list file is named only by a helper function and not by the function that
 draws its row, not a capture of a real mapping file.
 */
const HELPER_ONLY_MAPPING = [
  'dev.monochromatic.musicplayer.generated.SongRowKt -> aaa:',
  '    1:2:void rowWithLine():10:10 -> x',
  'dev.monochromatic.musicplayer.FolderNameListKt -> bbb:',
  '    1:2:void folderNameLine():20:20 -> y',
  'dev.monochromatic.musicplayer.SearchPageKt -> ccc:',
  '    1:2:void searchResultRow():30:30 -> z',
].join('\n',);

test('reports a row source whose profile names only a helper of the file', () => {
  assert.deepEqual(missingRowSources(BOUNDARY_PROFILE, HELPER_ONLY_MAPPING,), ['generated/SongRow.kt',],);
});

/**
 Made-up boundary input where the Search row function carries the hyphenated suffix Kotlin gives a value-class
 parameter, not a capture of a real mapping file.
 */
const MANGLED_ROW_MAPPING = [
  'dev.monochromatic.musicplayer.generated.SongRowKt -> aaa:',
  '    1:2:void SongRow():10:10 -> x',
  'dev.monochromatic.musicplayer.FolderNameListKt -> bbb:',
  '    1:2:void folderNameLine():20:20 -> y',
  'dev.monochromatic.musicplayer.SearchPageKt -> ccc:',
  '    1:2:void searchResultRow-tOXsyB8():30:30 -> z',
].join('\n',);

test('accepts a row function whose Kotlin value-class name has a suffix', () => {
  assert.deepEqual(missingRowSources(BOUNDARY_PROFILE, MANGLED_ROW_MAPPING,), [],);
});
