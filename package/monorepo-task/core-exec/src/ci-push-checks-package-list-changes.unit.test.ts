/**
 Controls for reading a list module by its entries: a changed entry picks the packages it names, a changed reason picks
 nobody, and anything the entries cannot explain picks every package as before.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { readFileSync, } from 'node:fs';

import {
  changedFoldersOfListTexts,
  PACKAGE_LIST_DATA_PATHS,
  selectTestedPackages,
  testedPackagesOf,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

/**
 One range of changed paths.
 */
type ChangedPaths = {
  readonly start: string;
  readonly paths: ReadonlySet<string>;
};

//region Fixtures

/**
 A commit the ranges start at.
 */
const BASE = 'a'.repeat(40,);
/**
 The commit under test.
 */
const HEAD = 'b'.repeat(40,);
/**
 A list module whose entries name two packages.
 */
const TWO_ENTRIES = [
  'export const PACKAGE_TEST_RUNNER_NEEDS = [',
  '  {',
  '    folder: \'package/a/core\',',
  '    needs: [\'tool:a\',],',
  '    reason: \'its tests need a\',',
  '  },',
  '  {',
  '    folder: \'package/b/core\',',
  '    needs: [\'tool:b\',],',
  '    reason: \'its tests need b\',',
  '  },',
  '];',
  '',
].join('\n',);
/**
 A list module with a changed reason for `package/a/core`.
 */
const REASON_CHANGED = TWO_ENTRIES.replace('its tests need a', 'other words',);
/**
 A list module with a changed need for `package/a/core`.
 */
const NEED_CHANGED = TWO_ENTRIES.replace('\'tool:a\'', '\'tool:z\'',);
/**
 A list module with a changed task address in a tasks array.
 */
const TASKS_BEFORE = [
  'export const TEST_TASKS_NO_JOB_RUNS = [',
  '  {',
  '    reason: \'a reason\',',
  '    tasks: [\'//package/a/core:test.one\',],',
  '  },',
  '];',
  '',
].join('\n',);
/**
 A list module with a second task address in the same entry.
 */
const TASKS_AFTER = TASKS_BEFORE.replace('test.one', 'test.two',);
/**
 A list module with a glob over packages.
 */
const GLOB_BEFORE = [
  'export const TEST_TASKS_NO_JOB_RUNS = [',
  '  {',
  '    reason: \'a reason\',',
  '    tasks: [\'//package/a/core:test.one\',],',
  '  },',
  '];',
  '',
].join('\n',);
/**
 A list module whose glob changed.
 */
const GLOB_AFTER = GLOB_BEFORE.replace('//package/a/core:test.one', '//package/*/*:test.*',);
/**
 A record of tools by package folder.
 */
const RECORD_BEFORE = [
  'export const TOOLS = {',
  '  \'package/a/core\': [\'cargo-about\',],',
  '  \'package/b/core\': [\'zig\',],',
  '};',
  '',
].join('\n',);
/**
 The same record with one entry's tool changed.
 */
const RECORD_AFTER = RECORD_BEFORE.replace('cargo-about', 'cargo-nextest',);

/**
 A list of measured times, which divides the packages over machines.
 */
const MEASURED_TIMES = 'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-times.data.json';

/**
 A range that changed one path.
 */
function rangeOf(path: string,): ChangedPaths {
  return {
    start: BASE,
    paths: new Set([path,],),
  };
}

/**
 Three packages with unit tests, and one job file that is the changed list module.
 */
function testableWithList(): ReturnType<typeof testedPackagesOf> & {
  readonly jobFiles: readonly string[]
} {
  /**
   The packages the selection can test.
   */
  const tested = testedPackagesOf({
    buildFiles: new Map([
      'package/a/core',
      'package/b/core',
      'package/c/core',
    ].map(function entryOf(folder: string,) {
      return [
        folder,
        'adhoc_tool(\n    name="test.unit",\n)\n',
      ] as const;
    },),),
    tsconfigTexts: new Map(),
    rootBuildText: '',
    otherChecksTasks: [],
    exemptions: [],
  },);
  return {
    ...tested,
    jobFiles: [PACKAGE_LIST_DATA_PATHS[0] ?? '', MEASURED_TIMES,],
  };
}

/**
 The selection of one list path whose two versions are supplied.

 @param path - the changed list module

 @param before - its text at the start of the range

 @param after - its text under test

 @returns the selection

 @example
 ```ts
 await selectionOfList({ path: PACKAGE_LIST_DATA_PATHS[0], before: TWO_ENTRIES, after: REASON_CHANGED });
 ```
 */
async function selectionOfList({
  path,
  before,
  after,
}: {
  readonly path: string;
  readonly before: string;
  readonly after: string;
},) {
  return await selectTestedPackages({
    changed: rangeOf(path,),
    redPackages: [],
    graph: {
      folderOfName: new Map(),
      declares: new Map(),
    },
    testable: testableWithList(),
    headCommit: HEAD,
    textAt: async function textAt({ commit, path: file, }) {
      if (file !== path) return '';
      return commit === BASE ? before : after;
    },
  },);
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: changedFoldersOfListTexts.name,
      children: [
        it({
          name: 'names nothing for malformed text, a glob, or a change outside the entries',
          fn: async () => {
            expect(await changedFoldersOfListTexts({
              before: TWO_ENTRIES,
              after: TWO_ENTRIES.replace('{', '{ broken'),
            },),).toStrictEqual({ present: false, },);
            expect(await changedFoldersOfListTexts({
              before: GLOB_BEFORE,
              after: GLOB_AFTER,
            },),).toStrictEqual({ present: false, },);
            expect(await changedFoldersOfListTexts({
              before: TWO_ENTRIES,
              after: `export const OTHER = ['a',];\n${TWO_ENTRIES}`,
            },),).toStrictEqual({ present: false, },);
          },
        },),
        it({
          name: 'names nobody for a changed reason or comment and for a reordered entry',
          fn: async () => {
            expect(await changedFoldersOfListTexts({
              before: TWO_ENTRIES,
              after: REASON_CHANGED,
            },),).toStrictEqual({ present: true, value: [], },);
            expect(await changedFoldersOfListTexts({
              before: TWO_ENTRIES,
              after: `// A comment names nobody.\n${TWO_ENTRIES}`,
            },),).toStrictEqual({ present: true, value: [], },);
            /**
             The two entries in the other order.
             */
            const reversed = [
              'export const PACKAGE_TEST_RUNNER_NEEDS = [',
              '  {',
              '    folder: \'package/b/core\',',
              '    needs: [\'tool:b\',],',
              '    reason: \'its tests need b\',',
              '  },',
              '  {',
              '    folder: \'package/a/core\',',
              '    needs: [\'tool:a\',],',
              '    reason: \'its tests need a\',',
              '  },',
              '];',
              '',
            ].join('\n',);
            expect(await changedFoldersOfListTexts({
              before: TWO_ENTRIES,
              after: reversed,
            },),).toStrictEqual({ present: true, value: [], },);
          },
        },),
        it({
          name: 'names nothing for a list that holds more than data, which a comparison could miss',
          fn: async () => {
            /**
             Three lists a comparison as data would call equal.
             */
            const lists = [
              'new Map([[\'package/a/core\', 1,],],)',
              '() => \'package/a/core\'',
              '[{ folder: \'package/a/core\', when: () => true, },]',
            ];
            /**
             What each of them is said to have changed.
             */
            const answers = await Promise.all(lists.map(async function changedOf(list: string,) {
              return await changedFoldersOfListTexts({
                before: `export const LIST = ${list};\n`,
                after: `export const LIST = ${list.replace('a/core', 'b/core',)};\n`,
              },);
            },),);
            expect(answers,).toStrictEqual(lists.map(function unread() {
              return { present: false, };
            },),);
          },
        },),
        it({
          name: 'loads every list this checkout holds, so none chooses every package for want of reading it',
          fn: async () => {
            /**
             Each list with what comparing it with itself says.
             */
            const answers = await Promise.all(PACKAGE_LIST_DATA_PATHS.map(async function readOf(path: string,) {
              /**
               The list as this checkout holds it.
               */
              const text = readFileSync(new URL(`../../../../${path}`, import.meta.url,), 'utf8',);
              return [
                path,
                await changedFoldersOfListTexts({ before: text, after: text, },),
              ];
            },),);
            expect(answers,).toStrictEqual(PACKAGE_LIST_DATA_PATHS.map(function followed(path: string,) {
              return [
                path,
                { present: true, value: [], },
              ];
            },),);
          },
        },),
        it({
          name: 'names the packages of entries that changed, were added or were removed',
          fn: async () => {
            expect(await changedFoldersOfListTexts({
              before: TWO_ENTRIES,
              after: NEED_CHANGED,
            },),).toStrictEqual({ present: true, value: ['package/a/core',], },);
            expect(await changedFoldersOfListTexts({
              before: TASKS_BEFORE,
              after: TASKS_AFTER,
            },),).toStrictEqual({ present: true, value: ['package/a/core',], },);
            expect(await changedFoldersOfListTexts({
              before: RECORD_BEFORE,
              after: RECORD_AFTER,
            },),).toStrictEqual({ present: true, value: ['package/a/core',], },);
            /**
             A list module with a third entry.
             */
            const added = TWO_ENTRIES.replace(
              '\n];',
              [
                '',
                '  {',
                '    folder: \'package/c/core\',',
                '    needs: [\'tool:c\',],',
                '    reason: \'its tests need c\',',
                '  },',
                '];',
              ].join('\n',),
            );
            expect(await changedFoldersOfListTexts({
              before: TWO_ENTRIES,
              after: added,
            },),).toStrictEqual({ present: true, value: ['package/c/core',], },);
            /**
             The list module with the second entry removed.
             */
            const removed = [
              'export const PACKAGE_TEST_RUNNER_NEEDS = [',
              '  {',
              '    folder: \'package/a/core\',',
              '    needs: [\'tool:a\',],',
              '    reason: \'its tests need a\',',
              '  },',
              '];',
              '',
            ].join('\n',);
            expect(await changedFoldersOfListTexts({
              before: TWO_ENTRIES,
              after: removed,
            },),).toStrictEqual({ present: true, value: ['package/b/core',], },);
          },
        },),
      ],
    },),
    describe({
      name: 'the package tests selection over a changed list module',
      children: [
        it({
          name: 'selects the sample for a changed job list, and the packages of a changed entry too',
          fn: async () => {
            /**
             The list path every selection changes.
             */
            const path = PACKAGE_LIST_DATA_PATHS[0] ?? '';
            /**
             The selection for a changed reason.
             */
            const reasonOnly = await selectionOfList({
              path,
              before: TWO_ENTRIES,
              after: REASON_CHANGED,
            },);
            expect(reasonOnly.all,).toBe(false,);
            expect(reasonOnly.packages,).toContain('package/a/core',);
            /**
             The selection for a changed need.
             */
            const changedEntry = await selectionOfList({
              path,
              before: TWO_ENTRIES,
              after: NEED_CHANGED,
            },);
            expect(changedEntry.all,).toBe(false,);
            expect(changedEntry.packages,).toContain('package/a/core',);
          },
        },),
        it({
          name: 'selects the sample for a list of measured times, whatever changed in it',
          fn: async () => {
            /**
             What a change to the measured times selects.
             */
            const selection = await selectionOfList({
              path: MEASURED_TIMES,
              before: '{"package/a/core": 1}',
              after: '{"package/a/core": 9, "package/b/core": 2}',
            },);
            expect(selection.all,).toBe(false,);
            expect(selection.packages,).toContain('package/a/core',);
          },
        },),
        it({
          name: 'reads the list from an exact shared pattern when the job files are not in the testable packages',
          fn: async () => {
            /**
             The list path every selection changes.
             */
            const path = PACKAGE_LIST_DATA_PATHS[0] ?? '';
            /**
             What can be tested, without job files.
             */
            const testable = {
              ...testedPackagesOf({
                buildFiles: new Map([
                  'package/a/core',
                  'package/b/core',
                ].map(function entryOf(folder: string,) {
                  return [
                    folder,
                    'adhoc_tool(\n    name="test.unit",\n)\n',
                  ] as const;
                },),),
                tsconfigTexts: new Map(),
                rootBuildText: '',
                otherChecksTasks: [],
                exemptions: [],
              },),
              jobFiles: [],
            };
            /**
             The browser tests selection with the list as an exact shared pattern.
             */
            const selection = await selectTestedPackages({
              changed: rangeOf(path,),
              redPackages: [],
              graph: {
                folderOfName: new Map(),
                declares: new Map(),
              },
              testable,
              headCommit: HEAD,
              textAt: async function textAt({ commit, path: file, }) {
                if (file !== path) return '';
                return commit === BASE ? TWO_ENTRIES : NEED_CHANGED;
              },
              sharedInputPatterns: [path,],
            },);
            expect(selection,).toStrictEqual({
              all: false,
              packages: ['package/a/core',],
            },);
          },
        },),
        it({
          name: 'selects every package when the list cannot be read or its text outside the entries changed',
          fn: async () => {
            /**
             The list path every selection changes.
             */
            const path = PACKAGE_LIST_DATA_PATHS[0] ?? '';
            expect((await selectionOfList({
              path,
              before: TWO_ENTRIES,
              after: '{ malformed',
            },)).all,).toBe(true,);
            expect((await selectionOfList({
              path,
              before: TWO_ENTRIES,
              after: `export const OTHER = ['a',];\n${TWO_ENTRIES}`,
            },)).all,).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
