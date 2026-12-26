/**
 The reading of the check catalogue's changes: a change selects only the packages whose tasks it moved, and one that
 cannot be read keeps the file a program the jobs run, which selects everything.

 @module
 */

import { readFileSync, } from 'node:fs';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  catalogueChangeOfRange,
  CHECK_CATALOGUE_DATA_PATH,
  packageTasksWrittenIn,
  retaskedFoldersOf,
  selectTestedPackages,
  sharedPatternsWithJobFiles,
  testedPackagesOf,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  CHECK_CATALOGUE,
  type ChangedPaths,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';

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
 A catalogue that names one package's build.
 */
const ONE_TASK = "task: '//package/a/core:build',\n// see `//package/c/core:test:unit`\ntask: '//:check.files',\n";

/**
 The same catalogue naming a second package's tests.
 */
const TWO_TASKS = `${ONE_TASK}task: '//package/b/core:test:unit',\n`;

/**
 A range that changed the catalogue.
 */
const CATALOGUE_CHANGED: ChangedPaths = {
  start: BASE,
  paths: new Set([CHECK_CATALOGUE_DATA_PATH,],),
};

/**
 A reader that holds one text at the start of the range and another at the commit under test.

 @param before - the text at the start

 @param after - the text under test

 @returns the reader

 @example
 ```ts
 readerOf({ before: ONE_TASK, after: TWO_TASKS });
 ```
 */
function readerOf({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},) {
  return async function textAt({ commit, }: { readonly commit: string; },): Promise<string> {
    return commit === BASE ? before : after;
  };
}

/**
 What a change of the catalogue alone selects of three packages, where the job runs the catalogue.

 @param before - the catalogue at the start

 @param after - the catalogue under test

 @returns the selection

 @example
 ```ts
 await selected({ before: ONE_TASK, after: ONE_TASK });
 ```
 */
async function selected({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},) {
  /**
   Three packages with tests.
   */
  const testable = testedPackagesOf({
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
  return await selectTestedPackages({
    changed: CATALOGUE_CHANGED,
    redPackages: [],
    graph: {
      folderOfName: new Map(),
      declares: new Map(),
    },
    testable: {
      ...testable,
      jobFiles: [CHECK_CATALOGUE_DATA_PATH,],
    },
    headCommit: HEAD,
    textAt: readerOf({
      before,
      after,
    },),
  },);
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: packageTasksWrittenIn.name,
      children: [
        it({
          name: 'finds the package tasks written as strings, not those a comment names or the root\'s',
          fn: async () => {
            expect([...packageTasksWrittenIn(TWO_TASKS,),],).toStrictEqual([
              '//package/a/core:build',
              '//package/b/core:test:unit',
            ],);
          },
        },),
        it({
          name: 'finds every task a check of the catalogue runs in the catalogue\'s own source',
          fn: async () => {
            /**
             The tasks the catalogue's data writes.
             */
            const written = packageTasksWrittenIn(readFileSync(
              fileURLToPath(new URL(
                `../../../../${CHECK_CATALOGUE_DATA_PATH}`,
                import.meta.url,
              ),),
              'utf8',
            ),);
            /**
             The package tasks the checks run that the source does not write.
             */
            const unwritten = CHECK_CATALOGUE.map(function taskOf(check: PushCheck,): string {
              return check.task ?? '';
            },)
              .filter(function isUnwritten(task: string,): boolean {
                return task.startsWith('//package/',) && (!written.has(task,));
              },);
            expect(written.size,).toBeGreaterThan(0,);
            expect(unwritten,).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: retaskedFoldersOf.name,
      children: [
        it({
          name: 'gives the folders of tasks only one side writes, a renamed task among them',
          fn: async () => {
            expect(retaskedFoldersOf({
              before: ONE_TASK,
              after: TWO_TASKS,
            },),).toStrictEqual(['package/b/core',],);
            expect(retaskedFoldersOf({
              before: TWO_TASKS,
              after: ONE_TASK,
            },),).toStrictEqual(['package/b/core',],);
            expect(retaskedFoldersOf({
              before: ONE_TASK,
              after: ONE_TASK.replace(
                ':build',
                ':lint:types',
              ),
            },),).toStrictEqual(['package/a/core',],);
            expect(retaskedFoldersOf({
              before: ONE_TASK,
              after: `// more\n${ONE_TASK}`,
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: catalogueChangeOfRange.name,
      children: [
        it({
          name: 'reads nothing for a range that left the file alone, a whole tree, or a commit without it',
          fn: async () => {
            /**
             A reader that holds both catalogues.
             */
            const textAt = readerOf({
              before: ONE_TASK,
              after: TWO_TASKS,
            },);
            expect(await catalogueChangeOfRange({
              changed: {
                start: BASE,
                paths: new Set(['pants.toml',],),
              },
              headCommit: HEAD,
              textAt,
            },),).toStrictEqual({},);
            expect(await catalogueChangeOfRange({
              changed: {
                ...CATALOGUE_CHANGED,
                start: 'whole-tree',
              },
              headCommit: HEAD,
              textAt,
            },),).toStrictEqual({},);
            expect(await catalogueChangeOfRange({
              changed: CATALOGUE_CHANGED,
              headCommit: HEAD,
              textAt: readerOf({
                before: '',
                after: TWO_TASKS,
              },),
            },),).toStrictEqual({},);
            expect(await catalogueChangeOfRange({
              changed: CATALOGUE_CHANGED,
              headCommit: HEAD,
              textAt,
            },),).toStrictEqual({ retasked: ['package/b/core',], },);
          },
        },),
      ],
    },),
    describe({
      name: 'what a catalogue change selects',
      children: [
        it({
          name: 'tests the sample for a change that moves no task, and the moved task\'s package too when one does',
          fn: async () => {
            expect((await selected({
              before: ONE_TASK,
              after: ONE_TASK,
            },)).packages,).toStrictEqual(['package/a/core',],);
            expect((await selected({
              before: ONE_TASK,
              after: TWO_TASKS,
            },)).packages,).toStrictEqual([
              'package/a/core',
              'package/b/core',
            ],);
          },
        },),
        it({
          name: 'tests every package when the file cannot be read at the start of the range',
          fn: async () => {
            expect((await selected({
              before: '',
              after: ONE_TASK,
            },)).all,).toBe(true,);
          },
        },),
        it({
          name: 'is left out of the files that select everything for the closure, Oxlint and browser checks',
          fn: async () => {
            expect(sharedPatternsWithJobFiles({
              patterns: ['package/monorepo-task/',],
              jobFiles: [CHECK_CATALOGUE_DATA_PATH,],
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
